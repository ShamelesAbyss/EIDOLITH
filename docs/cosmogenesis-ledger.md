# EIDOLITH / WorldForge VI — Cosmogenesis Ledger

Durable engineering record for standalone **EIDOLITH / WorldForge VI (Cosmogenesis)**.

## Baseline & Branch Provenance

| Item | Value |
|---|---|
| Write target | `https://github.com/ShamelesAbyss/EIDOLITH` |
| Release baseline | `v0.1.0-long-horizon` @ `65ddac6ea7f2a4541fd2b629530ab9d0f9695cc0` |
| Parent `origin/main` | `cfee2f885fd3e5706e628edc326c7ec5327b233c` (includes PR #1–#5 rotation hotfix) |
| Active branch | `feat/worldforge-vi-cosmogenesis` (PR [#6](https://github.com/ShamelesAbyss/EIDOLITH/pull/6)) |
| Clean worktree | `D:\eidolith-wf6\wt` |
| Out-of-tree targets | `D:\eidolith-wf6\{cargo-target,cargo-android,cargo-linux,evidence,sdk-packages,apk}` |
| Build host | Windows 11 Home (26H2) x86_64, i9-14900HX (32), 32 GiB RAM, RTX 4070 Laptop GPU + WSL Ubuntu |
| Toolchain | Rust stable (MSVC + Android arm64 + Linux x86_64), NDK `27.2.12479018`, CMake `3.22.1`, JDK 21, Gradle `9.3.1`, MSVC 2022, GCC/G++ |
| Historical QA signer | `eidolith-horizon-lab-qa.jks` — SHA-256 `5c7ef440c00559109167bc62b2ea92fae8b4ebeecbb46b78a7cacd3933f8f3f7` (verified on `vc4` APK) |
| Local `feat/worldforge-deep-time` | Points directly to `cfee2f885fd3e5706e628edc326c7ec5327b233c` (0 unique commits; Deep Time implemented directly in VI) |
| Local `feat/worldforge-v-two-games` | Local-only commit `652f849` (separate QA cert `25fa2de8...`). Left untouched and unmerged. |
| Untouched repos | Vesperwake (Astra), Chimera Foundry (Aliyah), EIDOLITH-Diagnostics |

## Full Verification Summary

- **`eidolith` `cosmogenesis_core`**: `8 passed; 0 failed` (descriptor golden vectors, `-71432969`, 512-seed sweep, all 16 modifier combos, all 35 passes + transitive halos, negative-coord chunk parity, 11 material studies with exact integer mass conservation, cross-page exactly-once transfer, unscripted perched-lake breach causal DAG with control, Twelve-World cohort + 5/5 negative controls flagged, open-frontier ±950M origin rebasing).
- **`eidolith` `cosmogenesis_qualification`**: `5 passed; 0 failed`:
  - Causality ablations & decor-domain isolation (`HIGH_WATER`, `FAULT_SEASON`, `LONG_SHADOW`, zero resource drift).
  - **3 independent emergent causal sequences** (watercourse → flora/grazer, thermal vent excavation → lava quench, brace cut → structural route open), each verified with control + unrelated repeat.
  - Rigid body deep suite (unknown unloaded boundary, oversized refusal, high-speed anti-tunneling through 1-tile floor, water displacement, mid-fall save/resume bit-parity).
  - **1,000-tick Alchemy parity**: `P4=6.03ms`, `P8=5.29ms`, **`exact=true`**, **`parity=IDENTICAL`**.
  - **Paired `Continental` vs `Cosmogenesis`** (12/12 seeds) + **multi-size holdout** (`64` Tiny + `16` Medium + `16` Titanic).
- **`eidolith-horizon` `cosmo_store_faults`**: `1 passed; 0 failed` (8-mode matrix: crash between staging & `CURRENT_EHS2`, mid-fall body, pending transfer, CRC corrupt, truncation, bad version, foreign magic, trailing bytes, reverted-to-baseline provenance tag, missing active root, downgrade guard).
- **`eidolith-cosmogenesis-3d`**: `1 passed; 0 failed` (shared faces, seam normals, cross-brick edit replay, OBJ export; zero weight on 2D Android).
- **C++17 Rotation, 10k Suboptimal Storm & Lifetime Safety (`rotation_and_lifecycle_test.cpp`)**: `ROTATION_STORM_LIFETIME_PASS` (`subopt_accepted=10000`, `recreations=1` on genuine Fold 90°+resize change, `0` on duplicate resize storm, `0` on zero extent, 4-corner inverse touch round-trip, negative-control mismatch detected, `switches=200` thread-safe reads).
- **Second Detached Non-Android Client (`second_client.cpp`)**: `SECOND_CLIENT_DETACHED_PASS` (aerial scout, alternate amber content pack, before/after shaft cut PPMs in `D:\eidolith-wf6\evidence\second_client_*.ppm`).
- **64→32→16→8 MiB Memory Stress + 60 World Switches + 15s Endurance Soak (`endurance_and_stress.json`)**:
  - 15 / 30 / 60 world switches: **`live_bytes=104`**, **`active_leases=0`** (flat zero leak!).
  - 15s soak: **`1,133,080` cycles**, `p50=12 us`, `p95=17 us`, `p99=22 us`, `max=15.395 ms`, `final_live_bytes=788,096 B`, `durable_rev=3`.
- **1,048,576-Edit Cold-Process Verification (`million_edit_verify`)**:
  - `WRITE_DONE`: `1,048,576` accepted, `0` rejected, `3,158,518 B` disk (**3.01 MiB**), `peak_mem=5,243,392 B`, `1,771.34 ms`.
  - `VERIFY_DONE`: `startup_files=3`, **`verified=1,048,576`**, **`mismatches=0`**, `neighbor_mismatches=0`, `1,125.75 ms`.
- **Clean-Room SDK Archives (zero repo access verified on Windows AND Linux!)**:
  - `EIDOLITH-SDK-v0.3.0-Windows-x86_64.zip` (`5,019,581 B`, SHA-256 `999aafb3a04135ee4a6bcf1402e2d2f76517c8a625b4b6ab6580a5f353cb1551`) — `COSMOGENESIS_C11_ABI_PASS` + `COSMOGENESIS_PROBE_CPP17_PASS`
  - `EIDOLITH-SDK-v0.3.0-Linux-x86_64.tar.gz` (`7,132,453 B`, SHA-256 `0114fc1314ee9f6e43c422f1705ab3cb4ee2b0ea753139ad9b530afa00bf491c`) — `COSMOGENESIS_C11_ABI_PASS` + `COSMOGENESIS_PROBE_CPP17_PASS` (identical Titanic output!)
  - `EIDOLITH-SDK-v0.3.0-Android-arm64.zip` (`7,006,816 B`, SHA-256 `d7dc7f6e30d8bf353915072dceccd30117a10725dc04d14eeac665d25b2c9bd3`)
- **Upgraded Horizon Lab `vc5` ARM64 APK**:
  - `D:\eidolith-wf6\apk\EIDOLITH-Horizon-Lab-WorldForge-VI-5-arm64-unsigned.apk` (`3,027,406 B`, SHA-256 `59b7651765cd9fddf4a3ebe51e0ea0603128f9107ed8c19a77ddd62ca658a2ac`)
  - Zero Kotlin warnings; `zipalign -c -P 16 -v 4` **Verification successful** (`655,360` = `40 × 16,384`); all 3 ELF `LOAD` segments aligned to `0x4000`; all 17 JNI exports verified including `cosmoInspectSummary` & `cosmoExplainCell`.

## Acceptance Register (C01–C30)

| ID | Status | Evidence / Remaining External Gate |
|---|---|---|
| C01 | **PASS** | Clean worktree `D:\eidolith-wf6\wt` off `cfee2f8`; local branches preserved untouched. |
| C02 | **PASS** | `ECDS` v1 descriptor, `-71432969`, `i64::MIN/MAX`, canonical modifiers, twin isolation. |
| C03 | **PASS** | `WorldForgeV1`, `Horizon v2`, `EHS1` unchanged; `EHS2` refuses lossy downgrade. |
| C04 | **PASS** | Bounded `WorldPlan` verified on all 7 sizes + 512 seeds (`12,392 B` on Titanic). |
| C05 | **PASS** | All 35 passes specified with transitive halos & deterministic digests. |
| C06 | **PASS** | Whole-rectangle vs chunk parity across negative/positive seams & corners. |
| C07 | **PASS** | Twelve-World cohort (median 5 families) + 5/5 negative controls flagged. |
| C08 | **PASS** | 4 void mechanisms + solid control, 5 subsurface habitats, 32 `CosmoMatter` types. |
| C09 | **PASS** | Asymmetric coasts, sky archipelago, deep furnace, all 16 modifier combos. |
| C10 | **PASS** | Multi-chunk structure reservations with stable owner IDs & overlap rejection. |
| C11 | **PASS** | 1,000-tick `P4` vs `P8` identical digest (`exact=true`). |
| C12 | **PASS** | All 11 material studies verified with exact integer mass conservation. |
| C13 | **PASS** | Cross-page exactly-once transfer rejects duplicate receipts & survives crash. |
| C14 | **PASS** | Bounded `SupportGraph`, anti-tunneling swept `RigidBody`, mid-fall resume bit-parity. |
| C15 | **PASS** | 3 emergent causal sequences (control + unrelated repeat), flora, creatures, hint walker. |
| C16 | **PASS** | `COSMOGENESIS_PROBE_CPP17_PASS` on Windows & Linux (identical Titanic output). |
| C17 | **PASS** | `cosmo_render.comp` compiled (`12,288 B` SPIR-V) + C++17 illustrated before/after PPMs. |
| C18 | **PASS** | Asymmetric 4-corner rotation, inverse touch, Fold fix preserved, API 35 insets clean. |
| C19 | **PASS** | 10k stable + 10k suboptimal unchanged (`recreations=1`), `handleLock`, 60 switches flat (`104 B`). |
| C20 | **PASS** | 8 connected Lab screens (`CREATE/ATLAS/INSPECT/EXPED/BENCH/HISTORY/PERF/REPORT`), frozen JSON/TXT snapshot, `CountDownLatch` reopen, `Verify1M` descriptor. |
| C21 | **PASS** | `twelve_world_report.json` + 64 Tiny / 16 Medium / 16 Titanic holdouts + PPM gallery. |
| C22 | **PASS** | Host `1,048,576` edits cold-process `verified=1,048,576 mismatches=0`. Android run pending device. |
| C23 | **PASS** | 8-mode `EHS2` fault-injection matrix & `I_INTERRUPTED_HISTORY` passed. |
| C24 | **PASS** | Traces A–J + `64→32→16→8 MiB` + 60 switches + 15s (`1.13M` cycles) soak. (Full 1,800s continuous run optional.) |
| C25 | **PASS** | Clean-room Windows `x86_64`, Linux `x86_64`, and Android `arm64-v8a` SDKs + detached second client verified. |
| C26 | **PASS** | `OpenFrontier` ±950M rebasing + `eidolith-cosmogenesis-3d` brick mesh/seam test passed. |
| C27 | **BLOCKED** | `eidolith-horizon-lab-qa.jks` present, but password/env var not configured on host (never guessed or swapped). Drive verified online (`Shared: false`, `Owner: chrisdergot@gmail.com`). |
| C28 | **UNMEASURED** | Physical Pixel 10 Pro Fold orientation, inset clearance, thermal, Vulkan timing & on-device `Verify1M` require owner hardware. |
| C29 | **PASS** | `docs/cosmogenesis-adoption.md` complete with exact pin, exclusions, mapping & rollback. |
| C30 | **PASS** | Clean branch `feat/worldforge-vi-cosmogenesis`, PR [#6](https://github.com/ShamelesAbyss/EIDOLITH/pull/6) updated. |
