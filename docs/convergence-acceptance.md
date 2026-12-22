# EIDOLITH v0.2.0 | CONVERGENCE — Acceptance & Audit Ledger

Consolidated qualification record for **EIDOLITH `v0.2.0`**, merging PR [#6](https://github.com/ShamelesAbyss/EIDOLITH/pull/6) (**WorldForge VI: Cosmogenesis**, `1668059`) and PR [#7](https://github.com/ShamelesAbyss/EIDOLITH/pull/7) (**WorldForge VII: Overdrive**, `e2dfc23`) onto the animated Eclipse `main` baseline (`924852a`).

## Environment

| Item | Value |
| --- | --- |
| Build host | Windows 11 Home (26H2) `x86_64`, Intel Core i9-14900HX (32 logical CPUs), 31.78 GiB RAM |
| Discrete GPU | NVIDIA GeForce RTX 4070 Laptop GPU (Vulkan `1.4.351`) |
| Compilers & Tooling | Rust `1.100.x` (MSVC + `aarch64-linux-android` + WSL Linux `x86_64`), MSVC 2022, GCC/G++ (WSL Ubuntu), NDK `27.2.12479018`, CMake `3.22.1`, Gradle `9.3.1`, JDK 21 |
| Engine semver | `0.2.0` (unified across `VERSION`, `eidolith`, `eidolith-horizon`, `eidolith-ffi`, `eidolith-cosmogenesis-3d`) |
| Format / ABI versions | `WorldForgeV1` (unchanged), `Horizon v2` / `EHS1` (unchanged), `cosmogenesis-v4` ABI v4 / `EHS2` v2 |
| Android app version | `com.shamelessabyss.eidolith.horizonlab` (`versionCode = 5`, `versionName = "0.2.0-convergence"`) |

## Honest Status Legend

- **`VERIFIED_HOST`**: Compiled and executed cleanly on Windows `x86_64` and/or WSL Linux `x86_64` host.
- **`VERIFIED_GPU`**: Dispatched and read back on physical discrete GPU (`NVIDIA GeForce RTX 4070 Laptop GPU`, Vulkan `1.4.351`).
- **`EXPERIMENTAL_INTEGRATED`**: Opt-in module wired into `cosmogenesis-v4` runtime/FFI; not yet full-frame Android production default.
- **`PROTOTYPE_ONLY`**: Standalone research crate proving data-level feasibility; excluded from 2D Android builds.
- **`UNMEASURED`**: Not executed in this session (requires hardware or longer runtime window).
- **`BLOCKED_EXTERNAL`**: Requires external credential/device not present on this build host.

## Convergence Audit Findings (A–H) — Resolution Matrix

| Finding | Defect Found in Pre-Consolidation Audit | Fix Applied in `v0.2.0` | Regression Proof | Status |
| --- | --- | --- | --- | --- |
| **A** | `PassInspector` digests sampled final terrain across 35 spec entries rather than progressive stage output. | Added `execute_staged_rect()` in `cosmogenesis/pipeline.rs` (progressive coarse/stratigraphy/voids/reservoirs/furnace/structures across passes 1–35) and updated `PassInspector::inspect_rect()` to digest each real stage and diff `changed_cells` from the previous stage. Metadata-only passes report `changed_cells = 0` honestly. | `overdrive_core::audit_a_staged_pipeline_produces_real_stage_diffs` | **`VERIFIED_HOST`** |
| **B** | `overdrive/lighting.rs` only exercised `rebuild_reference()`. | Extracted `propagate_queue()`, added true incremental `apply_emitter_added()`, `apply_emitter_removed()`, `clear_and_reseed()`, and `apply_tile_changed()` tracking `stats.incremental_updates`. | `overdrive_core::audit_b_incremental_lighting_matches_reference_parity` (bit-for-bit match vs `rebuild_reference()` on add, remove, and skylight open) | **`VERIFIED_HOST`** |
| **C** | `overdrive/active_sim.rs` summed all resident cells per tick and allocated temporary vectors. | Added incremental `tracked_mass: i64`, reusable `batch_scratch: Vec<(i32, i32)>`, stack-allocated `targets: [(i32, i32); 5]`, and independent `audit_mass_exact()`. | `overdrive_core::audit_c_active_sim_incremental_mass_with_large_sleeping_field` (5,000 sleeping rock blocks skipped; `audit_mass_exact() == 0`) | **`VERIFIED_HOST`** |
| **D** | `overdrive/ecology_sim.rs` clamped elapsed ticks with `.min(16)` while advancing `target_tick`, breaking schedule invariance. | Removed `.min(16)` clamp in `advance_to()`; now steps each patch tick-by-tick (`while p.last_tick < target_tick`). Fixed stale test assertion (`r1.patches_grown == 10 && b1 == 160`). | `overdrive_core::audit_d_ecology_schedule_invariance` (`0->24` == `0->6->12->18->24` == `24x1`) | **`VERIFIED_HOST`** |
| **E** | `overdrive/broken_ridge.rs` searched real `WorldPlan` sites but ran the experiment on a small synthetic fixture. | Renamed synthetic path to `run_broken_ridge_synthetic_fixture()` (with API-compatible delegate) and added `run_broken_ridge_on_generated_world(site, variant)` sampling real `WorldPlan` tiles via `sample_cosmo_matter`. | `overdrive_core::audit_e_broken_ridge_runs_on_generated_world_terrain` | **`VERIFIED_HOST`** |
| **F** | `overdrive_10k_survey.rs` hardcoded `forced_side_caught = true`. | Replaced with real `side_balance_passes(left, right)` detector rejecting any empty side or `>85%` bias, with `assert!(forced_side_caught)` on `(1000, 0)`. | `overdrive_10k_survey` (`landmark_left=5022`, `landmark_right=4969`, `side_balanced=true`, `forced_side_control_caught=true`) | **`VERIFIED_HOST`** |
| **G** | `eidolith-cosmogenesis-3d` could be mistaken for a complete 3D engine in documentation. | Scoped honestly across `README.md`, `CHANGELOG.md`, `docs/sdk-quickstart.md`, and `docs/release-v0.2.0.md` as a standalone data/brick feasibility prototype excluded from 2D Android builds. | ELF/dynamic-symbol check on Android `libhorizon_lab.so` (0 `cosmogenesis_3d` symbols) | **`PROTOTYPE_ONLY`** |
| **H** | Overdrive `RevisionedViewCache` and `FlightRecorder` were tested standalone without runtime wiring. | Wired `RevisionedViewCache`, `FlightRecorder`, and `frame_counter` into `EidolithCosmoSessionV4::eidolith_cosmo_v4_sample_rect_matter` (clearing `view_cache` on `EHS2` load to prevent stale reads, using MSRV 1.70-compatible `match`). | `eidolith-ffi` tests + strict Clippy `-D warnings` + `cosmogenesis_c11` + `cosmogenesis_probe_cpp` + `second_client` | **`EXPERIMENTAL_INTEGRATED`** |

## Exact `v0.2.0` Qualification Matrix

| Gate | Platform / Tool | Measured Result | Status |
| --- | --- | --- | --- |
| Rust core tests (`eidolith` default + `vesperwake-adapter`) | Windows `x86_64`, `--locked --offline --release` | All test binaries passed (including all 11 `overdrive_core` & 8 `cosmogenesis_core` tests) | **`VERIFIED_HOST`** |
| `eidolith-horizon` & `eidolith-ffi` (default, `vesperwake-adapter`, `horizon-v2,cosmogenesis-v4`) | Windows `x86_64`, `--locked --offline --release` | All unit & fault tests passed | **`VERIFIED_HOST`** |
| Strict Clippy (`-D warnings`, `--all-targets --all-features`) | `eidolith-ffi`, `eidolith-horizon` | 0 errors, 0 warnings (MSRV `1.70.0` preserved) | **`VERIFIED_HOST`** |
| `eidolith-cosmogenesis-3d` brick/seam test | Windows `x86_64`, `--locked --offline --release` | `1 passed; 0 failed` (feasibility prototype only) | **`PROTOTYPE_ONLY`** |
| `cosmogenesis_survey` | Windows `x86_64` release | 12 worlds (`1.01 ms`), 64/64 holdout (`max 3,288 B`, `4.43 ms`), 4 fresh PPMs | **`VERIFIED_HOST`** |
| `overdrive_10k_survey` | Windows `x86_64` release | `10,000/10,000` bounded, `max=12,752 B`, `mean_families_sampled=5.43`, `left=5,022 / right=4,969`, `forced_side_control_caught=true`, `469.39 ms` | **`VERIFIED_HOST`** |
| **1,048,576** distinct edits cold-process verify | `million_edit_verify` (2 OS processes) | Write `1,628.56 ms` (`3,158,518 B`, `peak_mem=5,243,392 B`); Verify `startup_files=3`, `verified=1,048,576`, `mismatches=0`, `neighbor_mismatches=0`, `1,093.54 ms` | **`VERIFIED_HOST`** |
| **10,000,000** distinct edits cold-process verify | `verify_10m_overdrive` (2 OS processes) | Write `13,441.68 ms` (`20,195,988 B`, `peak_mem=10,486,272 B`); Verify `startup_files=3`, `verified=10,000,000`, `mismatches=0`, `sentinel_ok=true`, `5,772.71 ms` | **`VERIFIED_HOST`** |
| C11 ABI & C++17 probe (`cosmogenesis_v4.c`, `main.cpp`) | MSVC 2022 (`/W4 /WX` C11, `/W4` C++17) | `COSMOGENESIS_C11_ABI_PASS`, `COSMOGENESIS_PROBE_CPP17_PASS (tick=4 moves=4 reacts=0 probe=(18,1280))` | **`VERIFIED_HOST`** |
| Rotation / 10k suboptimal storm / thread lifetime | MSVC 2022 `rotation_and_lifecycle_test.cpp` | `ROTATION_STORM_LIFETIME_PASS (subopt_accepted=10000 recreations=1 switches=200 reads=2981)` (fixed test startup race via `reader_ready` handshake) | **`VERIFIED_HOST`** |
| Second detached non-Android client (`second_client.cpp`) | MSVC 2022 | `SECOND_CLIENT_DETACHED_PASS (medium 4096x1024 drone=(17,274) before_after_ppm=OK)` | **`VERIFIED_HOST`** |
| Desktop Vulkan compute dispatch + pixel readback | RTX 4070 Laptop GPU (`vulkan-1.dll`, API `1.4.351`) | Freshly compiled `cosmo_render.comp.spv` (`9,920 B`, `glslc -O`): `sentinel255=1 (255,0,255) lava=1 shell=1 corrosive=1 cursor=1` (`DESKTOP_VULKAN_COMPUTE_DISPATCH_PASS`) | **`VERIFIED_GPU`** |
| WSL Linux contracts, host checks & clean-room SDK | WSL Ubuntu (GCC/G++ UBSan) | `check-contracts.sh` (5/5 UBSan PASS), `check-worldforge-host.sh` (`WORLDFORGE_C_HOST_PASS`), `libeidolith_ffi.a` (`26,477,474 B`), clean-room `COSMOGENESIS_C11_ABI_PASS`, `HORIZON_V2_C11_PASS`, `COSMOGENESIS_PROBE_CPP17_PASS (tick=4 moves=4 reacts=0 probe=(18,1280))` | **`VERIFIED_HOST`** |
| Android `arm64-v8a` SDK + unsigned `vc5` APK alignment | NDK `27.2.12479018`, Gradle `9.3.1` | `libeidolith_ffi.a` (`27,538,868 B`), unsigned APK (`3,073,514 B`), `zipalign -c -P 16` **Verification successful**, all 3 ELF `LOAD` segments aligned to `0x4000`, `JNI_EXPORT_COUNT=23`, **`HAS_3D_SYMBOLS=0`** | **`VERIFIED_HOST`** (unsigned) |
| Prior VI 1,800s (30m) continuous host endurance soak | Carried forward from PR #7 (`e2dfc23`, `vi_soak_1800s.json`) | `147,056,847` cycles, `p50=11µs`, `p95=16µs`, `p99=20µs`, `max=51.305 ms`, `final_live_bytes=789,656 B` (not re-run on `v0.2.0` commit) | **`UNMEASURED`** (on exact `v0.2.0`) |
| VII 7,200s (2-hour) continuous endurance run | Host | Not executed within this session window | **`UNMEASURED`** |
| Horizon Lab `v0.2.0` QA APK signing & Drive upload | `eidolith-horizon-lab-qa.jks` (`5c7ef440...`) | Keystore file present on host, password/env var not configured (never guessed or replaced) | **`BLOCKED_EXTERNAL`** |
| Physical Pixel 10 Pro Fold (GrapheneOS) qualification | Touch-only route (`docs/first-phone-run.md`) | Requires owner device (no ADB/root permitted) | **`UNMEASURED`** |

## Explicit Known Limitations

1. Deep-furnace transition at `y = 3/4 * height` remains visually sharp in sampled cross-sections (`cosmogenesis-seed-gallery.png`).
2. `eidolith` library carries 12 pre-existing `collapsible_if` Clippy notices under Rust `1.100`; strict `-D warnings` Clippy is enforced on `eidolith-ffi` and `eidolith-horizon` matching CI.
3. Peak memory figures (`5.00 MiB` for 1M edits, `10.00 MiB` for 10M edits) represent engine-tracked allocations via `BudgetLedger`, not whole-process RSS/PSS.
4. `cosmo_vk_verify` verifies compute shader dispatch and readback on RTX 4070; it is not a full-frame interactive Vulkan presentation benchmark.
5. `eidolith-cosmogenesis-3d` currently emits only `-Y` exposed faces (full 6-face neighbor-culled meshing is queued for Operation Infinitum Part II).
