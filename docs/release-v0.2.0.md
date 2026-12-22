# EIDOLITH v0.2.0 | CONVERGENCE

**Release zero** of Operation Infinitum — consolidating **WorldForge VI (Cosmogenesis, PR [#6](https://github.com/ShamelesAbyss/EIDOLITH/pull/6))** and **WorldForge VII (Overdrive, PR [#7](https://github.com/ShamelesAbyss/EIDOLITH/pull/7))** onto the animated Eclipse `main` baseline (`924852a`) into one coherent, independently versioned standalone engine.

> **Scope note:** Production engine scope is **2D deterministic procedural generation, streaming, simulation, persistence, and native SDKs** (Rust, C11, C++17, Vulkan compute verification, Android ARM64 library). `eidolith-cosmogenesis-3d` is explicitly a standalone feasibility prototype excluded from the 2D Android runtime.

## What Changed Since v0.1.0-long-horizon

### WorldForge VI — Cosmogenesis (`eidolith::worldforge::cosmogenesis`)
- Canonical `ECDS` v1 `WorldDescriptor` supporting all 7 sizes (`Tiny` through `Titanic`), signed 64-bit seeds (`-71432969`, `i64::MIN`, `i64::MAX`), canonical modifiers, and twin world-ID isolation.
- Bounded `WorldPlan` (`<= 12,752 B` on `Titanic` across 10,000 seeds), asymmetric coasts, sky archipelago, deep furnace, 4 void mechanisms + solid-rock control, 5 subsurface habitats, multi-chunk structure reservations, and `32` `CosmoMatter` material IDs.
- 35-stage pipeline specification with transitive halo computation and progressive `execute_staged_rect()` / `PassInspector` stage digests & tile-diff reporting.
- Fixed-step `AlchemySolver` with exact integer mass conservation, 11 material studies, cross-page exactly-once transfer protocol, bounded `SupportGraph`, anti-tunneling swept `RigidBody`, flora/fauna/hint-walker behaviors, and causal DAG attribution.
- Opt-in **`EHS2`** atomic commit store (`eidolith-horizon::cosmo_store`) with crash recovery between staging and `CURRENT_EHS2`, CRC/truncation/version/magic fault guards, and explicit lossy-downgrade refusal.
- Opt-in **`cosmogenesis-v4`** C ABI (`eidolith_cosmogenesis_v4.h`) and C++17 RAII wrapper (`eidolith_cosmogenesis.hpp`) plus isolated `native/cosmogenesis-cpp` probe and detached second client.
- Experimental `OpenFrontier` (±950M origin rebasing) and standalone `eidolith-cosmogenesis-3d` feasibility prototype.

### WorldForge VII — Overdrive (`eidolith::worldforge::overdrive`)
- `RevisionedViewCache` (stationary no-op, 1-tile strip scroll, world-switch rebuild) and `FlightRecorder` (bounded pre-stall ring buffer), wired into `EidolithCosmoSessionV4`.
- True incremental RGB `LightingField` (`apply_emitter_added`, `apply_emitter_removed`, `apply_tile_changed`) verified bit-for-bit against `rebuild_reference()`.
- `ActiveAlchemySolver` with incremental `tracked_mass`, reusable `batch_scratch`, stack-allocated neighbor targets, zero per-tick sleeping-rock scans, and independent `audit_mass_exact()`.
- Schedule-invariant, reload-idempotent `EcologySim` (`0->24` matches `0->6->12->18->24` and 24 single ticks).
- Natural Broken Ridge site discovery plus explicit `run_broken_ridge_synthetic_fixture()` and `run_broken_ridge_on_generated_world()`.
- `overdrive_10k_survey` genuine `side_balance_passes()` negative-control detector rejecting forced `(1000, 0)` bias.
- Desktop Vulkan compute dispatch verification (`native/overdrive-vk/cosmo_vk_verify.cpp` -> `cosmo_render.comp.spv`) and `verify_10m_overdrive` 10-million-edit cold-process verification harness.

### Convergence Audit Fixes (A–H)
All eight audit findings identified prior to release were resolved with dedicated regression tests. See [`docs/convergence-acceptance.md`](https://github.com/ShamelesAbyss/EIDOLITH/blob/v0.2.0/docs/convergence-acceptance.md) for the exact table mapping findings A–H to code changes and tests.

## Measured Results on v0.2.0 (Windows 11 x86_64, i9-14900HX, RTX 4070 Laptop GPU)

| Check | Exact Result | Scope |
| --- | --- | --- |
| **1,048,576** distinct edits cold-process verify | Write `1,628.56 ms` (`3.01 MiB`, `peak_mem=5.00 MiB`); Verify `startup_files=3`, `verified=1,048,576`, `mismatches=0`, `neighbor_mismatches=0`, `1,093.54 ms` | Host (2 OS processes; tracked bytes, not RSS) |
| **10,000,000** distinct edits cold-process verify | Write `13,441.68 ms` (`20,195,988 B`, `peak_mem=10,486,272 B`); Verify `startup_files=3`, `verified=10,000,000`, `mismatches=0`, `sentinel_ok=true`, `5,772.71 ms` | Host (2 OS processes; tracked bytes, not RSS) |
| **10,000-seed** descriptor survey | `10,000/10,000` bounded, `max=12,752 B`, `mean_families_sampled=5.43`, `left=5,022 / right=4,969`, `forced_side_control_caught=true`, `469.39 ms` | Host (plan-level; 1,000 coherence-sampled) |
| **RTX 4070 Vulkan compute dispatch** | `cosmo_render.comp.spv` (`9,920 B`, `glslc -O`): `sentinel255=1 (255,0,255) lava=1 shell=1 corrosive=1 cursor=1` | Discrete GPU compute readback (not full-frame present) |
| **Rotation & 10k suboptimal storm** | `subopt_accepted=10,000`, `recreations=1`, `switches=200`, `reads=2,981` | Host C++17 simulation (fixed thread-startup handshake) |
| **Detached C11 / C++17 clients** | `COSMOGENESIS_C11_ABI_PASS`, `COSMOGENESIS_PROBE_CPP17_PASS`, `SECOND_CLIENT_DETACHED_PASS` | Host MSVC `/W4 /WX` (C11) & `/W4` (C++17) |
| **Android `arm64-v8a` unsigned APK (`vc5`)** | `3,073,514 B`, `zipalign -c -P 16` OK, all 3 ELF `LOAD` aligned to `0x4000`, `JNI_EXPORT_COUNT=23`, `HAS_3D_SYMBOLS=0` | Host cross-compile & alignment check (signing `BLOCKED_EXTERNAL`) |
| **WSL Linux `x86_64` clean-room SDK & UBSan** | 5/5 `check-contracts.sh` + `WORLDFORGE_C_HOST_PASS` + `COSMOGENESIS_C11_ABI_PASS` + `HORIZON_V2_C11_PASS` + `COSMOGENESIS_PROBE_CPP17_PASS` | WSL Ubuntu GCC/G++ (`-fsanitize=undefined` on contract/host tests) |

## Supported Platforms & SDK Entry Points

- **Windows x86_64** (`EIDOLITH-SDK-v0.2.0-Windows-x86_64.zip`): `eidolith_ffi.lib` with `horizon-v2` + `cosmogenesis-v4`, headers, `cosmo_render.comp.spv`, C11/C++17 examples.
- **Linux x86_64** (`EIDOLITH-SDK-v0.2.0-Linux-x86_64.tar.gz`): `libeidolith_ffi.a` with `horizon-v2` + `cosmogenesis-v4`, headers, `cosmo_render.comp.spv`, C11/C++17 examples.
- **Android ARM64** (`EIDOLITH-SDK-v0.2.0-Android-arm64.zip`): `arm64-v8a` `libeidolith_ffi.a` (API 26+, 16 KiB aligned guidance, zero 3D crate symbols).
- **Source, Docs & Benchmarks**: `EIDOLITH-Engine-v0.2.0-Source.zip`, `EIDOLITH-Documentation-v0.2.0.zip`, `EIDOLITH-Benchmark-Results-v0.2.0.zip`, `RELEASE-MANIFEST-v0.2.0.json`, `SHA256SUMS`.

See [`docs/sdk-quickstart.md`](https://github.com/ShamelesAbyss/EIDOLITH/blob/v0.2.0/docs/sdk-quickstart.md) for clean-room build commands.

## Compatibility & Versioning

| Identifier | Value | Compatibility |
| --- | --- | --- |
| Engine semver / tag | `0.2.0` / `v0.2.0` | Unified across all 4 crates |
| `WorldForgeV1` / `EWFG` | v1 | Unchanged; opt-in `vesperwake-adapter` preserved |
| `Horizon v2` / `EHS1` | v2 / v1 | Unchanged; additive & opt-in |
| `cosmogenesis-v4` / `EHS2` | ABI v4 / store v2 | Opt-in (`--features cosmogenesis-v4`); refuses lossy downgrade |
| Horizon Lab app version | `versionCode = 5`, `versionName = "0.2.0-convergence"` | Monotonic upgrade path preserved |

## Known Issues & External Gates

- **Horizon Lab QA APK signing (`BLOCKED_EXTERNAL`):** The historical QA keystore (`eidolith-horizon-lab-qa.jks`, cert SHA-256 `5c7ef440...`) is present outside Git, but its password/env var is not configured on the build host. No replacement or debug-signed APK is substituted as signed; the latest signed public APK remains [`v0.1.0-long-horizon`](https://github.com/ShamelesAbyss/EIDOLITH/releases/tag/v0.1.0-long-horizon).
- **Physical Pixel 10 Pro Fold (`UNMEASURED`):** Touch-only qualification on GrapheneOS requires owner hardware.
- **2-hour VII endurance run & fresh `v0.2.0` 30-min soak (`UNMEASURED`):** The prior 1,800s soak (`147M` cycles, `max=51.3 ms`) was measured on PR #6 commit `e2dfc23` and was not re-run on `v0.2.0`.
- **Deep furnace seam:** Visually crisp horizontal transition at `y = 3/4 * height` remains on the visual polish roadmap.
- **3D crate (`PROTOTYPE_ONLY`):** `eidolith-cosmogenesis-3d` currently emits `-Y` faces only (full 6-face neighbor-culled meshing ships in the Operation Infinitum Part II development branch).
