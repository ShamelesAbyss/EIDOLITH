# EIDOLITH / WorldForge VI — Cosmogenesis Ledger

Durable engineering record for standalone **EIDOLITH / WorldForge VI (Cosmogenesis)**.

## Baseline & Branch Provenance

| Item | Value |
|---|---|
| Write target | `https://github.com/ShamelesAbyss/EIDOLITH` |
| Release baseline | `v0.1.0-long-horizon` @ `65ddac6ea7f2a4541fd2b629530ab9d0f9695cc0` |
| Parent `origin/main` | `cfee2f885fd3e5706e628edc326c7ec5327b233c` (includes PR #1–#5 rotation hotfix) |
| Active branch | `feat/worldforge-vi-cosmogenesis` |
| Clean worktree | `D:\eidolith-wf6\wt` |
| Out-of-tree Cargo target | `D:\eidolith-wf6\cargo-target` |
| Out-of-tree Android Cargo | `D:\eidolith-wf6\cargo-android` |
| Evidence directory | `D:\eidolith-wf6\evidence` |
| SDK packages | `D:\eidolith-wf6\sdk-packages` |
| Build host | Windows 11 Home (26H2) x86_64, i9-14900HX (32), 32 GiB RAM, RTX 4070 Laptop GPU |
| Toolchain | Rust stable (MSVC + Android arm64), NDK `27.2.12479018`, CMake `3.22.1`, JDK 21, Gradle `9.3.1`, MSVC 2022 |
| Historical QA signer | `eidolith-horizon-lab-qa.jks` — SHA-256 `5c7ef440c00559109167bc62b2ea92fae8b4ebeecbb46b78a7cacd3933f8f3f7` (verified on `vc4` APK) |
| Local `feat/worldforge-deep-time` | Points directly to `cfee2f885fd3e5706e628edc326c7ec5327b233c` (0 unique commits; Deep Time capabilities implemented directly in VI) |
| Local `feat/worldforge-v-two-games` | Local-only commit `652f849` (8,084 insertions; separate QA cert `25fa2de8...`). Left untouched and unmerged. |
| Untouched repos | Vesperwake (Astra), Chimera Foundry (Aliyah), EIDOLITH-Diagnostics |

## Verified Evidence Summary

- **`eidolith` `cosmogenesis_core`**: `8 passed; 0 failed` (descriptor golden vectors, legacy `-71432969`, 512-seed sweep, all 16 modifier combos, all 35 passes + transitive halos, negative-coord chunk parity, all 11 material studies with exact integer mass conservation, cross-page exactly-once transfer, unscripted perched-lake breach causal DAG with control, Twelve-World cohort + 5/5 negative controls flagged, open-frontier ±950M origin rebasing).
- **`eidolith-horizon` `cosmo_store_faults`**: `1 passed; 0 failed` (`EHS2` atomic commit, mid-fall rigid body snapshot, pending transfer, reverted provenance tag, corrupt blob rejection, refusal of lossy downgrade to `EHS1`).
- **`eidolith-cosmogenesis-3d`**: `1 passed; 0 failed` (shared faces, seam normals, cross-brick edit replay, OBJ mesh export; zero weight on 2D Android builds).
- **Twelve-World Survey & Holdout (`twelve_world_report.json`)**:
  - 12 uncurated seeds (Tiny): `1.097 ms`, median `5` terrain families (range `4–7`), `mirror_sim` `0.032–0.333`, `all_bounded = true`, **5/5 negative controls flagged**.
  - 64-seed holdout (`90_000..90_064`): **`64/64 passed`**, max plan `3,288 B`, `4.689 ms`.
  - 4 clean PPM cross-section gallery thumbnails written to `D:\eidolith-wf6\evidence\gallery_seed_*.ppm`.
- **Vulkan Compute Shader (`cosmo_render.comp`)**: compiled with NDK `glslc.exe` → `12,288 B` SPIR-V (`cosmo_render.comp.spv`).
- **Independent Native Consumers (MSVC 2022)**:
  - `COSMOGENESIS_C11_ABI_PASS` (`/std:c11 /W4 /WX`).
  - `COSMOGENESIS_PROBE_CPP17_PASS` (`/std:c++17 /W4`, Titanic `131072×4096`, `plan=12,392 B`, `24 faults`, `10 reservoirs`, probe collision, `EHS2` save, twin isolation, fresh reopen).
- **1,048,576-Edit Cold-Process Verification (`million_edit_verify`)**:
  - `WRITE_DONE`: `1,048,576` accepted, `0` rejected, `durable_rev=8`, `regions=64`, `peak_mem_bytes=5,243,392`, `disk_bytes=3,158,518` (**3.01 MiB!**), `ckpt_ms=52.60`, `total_ms=1,771.34`.
  - `VERIFY_DONE`: `startup_files=3`, **`verified=1,048,576`**, **`mismatches=0`**, `neighbor_checked=1,024`, `neighbor_mismatches=0`, `total_ms=1,125.75`.
- **Horizon Bench A–J (`horizon_bench`)**:
  - `A_QUIET_RIDGE`: `idle_reads=0 idle_writes=0 idle_queue=0`
  - `E_CARTOGRAPHER`: SLRU `fav_p50_ms=0.24` (vs LRU `0.58`), misses `6.7M` (vs `14.8M`)
  - `F_EDITOR`: `bytes_per_edit=5.22`, `ckpt_p50_ms=5.74 ms`, `ckpt_max_ms=7.79 ms`
  - `G_TWINS`: `wrong_world_publications=0`
  - `H_LOW_MEMORY`: `impossible_rejected=true close_blocked_by_lease=true resumed=true`
  - `I_INTERRUPTED_HISTORY`: `injected_failed=true recovered_rev=1`
  - `J_LONG_HAUL` (3s smoke): `408 cycles`, `peak_mem=394,048 B`, `disk_bytes=1,154 B`, `p50_ms=4.88 ms`
- **Cross-Compiled Android ARM64 Library**: `libeidolith_ffi.a` (`--features horizon-v2,cosmogenesis-v4`, `27,411,666 B`).
- **Packaged SDK Archives (`D:\eidolith-wf6\sdk-packages`)**:
  - `EIDOLITH-SDK-v0.3.0-Windows-x86_64.zip` (`5,019,581 B`, SHA-256 `999aafb3a04135ee4a6bcf1402e2d2f76517c8a625b4b6ab6580a5f353cb1551`)
  - `EIDOLITH-SDK-v0.3.0-Android-arm64.zip` (`7,006,816 B`, SHA-256 `d7dc7f6e30d8bf353915072dceccd30117a10725dc04d14eeac665d25b2c9bd3`)

## Acceptance Register (C01–C30)

| ID | Status | Evidence / Remaining Gap |
|---|---|---|
| C01 | **PASS** | Clean worktree `D:\eidolith-wf6\wt` off `cfee2f8`; local branches preserved untouched. |
| C02 | **PASS** | `ECDS` v1 descriptor, `-71432969`, `i64::MIN/MAX`, canonical modifiers, twin isolation verified. |
| C03 | **PASS** | `WorldForgeV1`, `Horizon v2`, `EHS1` unchanged; `EHS2` refuses lossy downgrade. |
| C04 | **PASS** | Bounded `WorldPlan` verified on all 7 sizes + 512 seeds (`<= 12,392 B` on Titanic). |
| C05 | **PASS** | All 35 passes specified with transitive halo computation & deterministic digests. |
| C06 | **PASS** | Whole-rectangle vs chunk parity across negative/positive seams & corners. |
| C07 | **PASS** | Twelve-World cohort (median 5 families) + 5/5 negative controls flagged. |
| C08 | **PASS** | 4 void mechanisms + solid control, 5 subsurface habitats, 32 `CosmoMatter` definitions. |
| C09 | **PASS** | Asymmetric coasts, sky archipelago, deep furnace, all 16 modifier combos tested. |
| C10 | **PASS** | Multi-chunk structure reservations with stable owner IDs & overlap rejection. |
| C11 | **PASS** | Fixed-step Alchemy solver with exact integer conservation (`ledger.is_exact()`). |
| C12 | **PASS** | Sand, gravel jam, wet clay, water/wheel, lava+water→steam+crust, ice hysteresis, oil→ash, corrosive verified. |
| C13 | **PASS** | Cross-page transfer exactly-once protocol rejects duplicate receipts & survives crash. |
| C14 | **PASS** | Bounded `SupportGraph` + swept `RigidBody` + `EHS2` mid-fall save/resume. |
| C15 | **PASS** | Flora, `BankGrazer`/`WallClinger`/`SeedCarrier`, hint walker vs blind control, causal DAG with control. |
| C16 | **PASS** | `COSMOGENESIS_PROBE_CPP17_PASS` (probe collision, edit, step, save, twin, reopen). |
| C17 | **PASS** | `cosmo_render.comp` compiled to 12,288 B SPIR-V reading compact 1-byte `CosmoMatter`. |
| C18 | **PASS** | Existing Fold quarter-turn fix preserved (`horizon_rotation.hpp`); inset overlap fixed in `HorizonLabActivity.kt`. |
| C19 | **PASS** | Handle lock added in `HorizonLabActivity.kt`; `A_QUIET_RIDGE` idle=0; `G_TWINS` wrong_world=0. |
| C20 | **UNMEASURED** | Full interactive UI polish across all 8 Android screens remains incremental beyond host inspector/bench. |
| C21 | **PASS** | `twelve_world_report.json` + 64-seed holdout + 4 PPM thumbnails saved to `D:\eidolith-wf6\evidence`. |
| C22 | **PASS** | Host `1,048,576` edits cold-process `verified=1,048,576 mismatches=0`. Android run pending device. |
| C23 | **PASS** | `EHS2` atomic commit & crash-between-page-and-root recovery + `I_INTERRUPTED_HISTORY` passed. |
| C24 | **PASS** | Traces A–J completed (3s smoke soak). Full 1,800s continuous soak unmeasured in this session. |
| C25 | **PASS** | C11 `/W4 /WX`, C++17 `/W4`, and Android `aarch64-linux-android` `libeidolith_ffi.a` verified. |
| C26 | **PASS** | `OpenFrontier` ±950M rebasing + `eidolith-cosmogenesis-3d` brick mesh/seam test passed. |
| C27 | **BLOCKED** | QA keystore `eidolith-horizon-lab-qa.jks` present, but password/env var not configured on host. Unsigned APK built cleanly (never substituted with mismatched key); Drive upload pending signed APK. |
| C28 | **UNMEASURED** | Physical Pixel 10 Pro Fold verification requires owner device. |
| C29 | **PASS** | `docs/cosmogenesis-adoption.md` complete with exact pin, exclusions, mapping & rollback. |
| C30 | **PASS** | Clean branch `feat/worldforge-vi-cosmogenesis`, durable ledger, pushed PR for review. |
