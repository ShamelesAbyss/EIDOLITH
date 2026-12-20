# Operation WorldForge IV — Evidence Index & Acceptance Register

- **Repository:** `ShamelesAbyss/EIDOLITH`
- **Branch:** `feat/worldforge-long-horizon`
- **Base (PR #3 head):** `5ac9b195bf75831039d4d87334fd42c10cc62034` (`feat/worldforge-discovery`)
- **Host:** Windows 11 x86_64, Intel i9-14900HX (32 logical CPUs), 31.8 GiB RAM, NVIDIA GeForce RTX 4070 Laptop GPU (hardware Vulkan)
- **Isolated outputs:** `D:\tmp\worldforge-iv\` (`cargo-target`, `native-build`, `sdk-stage`, `stores`, `evidence`, `android-out`)

## Acceptance Register (H01–H24)

| ID | Status | Scope / Notes | Evidence |
|---|---|---|---|
| H01 | PASS | Clean clone, dedicated worktree `wt-eidolith-long-horizon`, branch off PR #3 head `5ac9b19`, isolated outputs under `D:\tmp\worldforge-iv\`, zero edits to Vesperwake or `EIDOLITH-Diagnostics` | `git worktree list`, `git log` |
| H02 | PASS | Default `eidolith` (all tests 0 failed), default `eidolith-ffi` (6/6 + `clippy -D warnings`), unmodified `worldforge_v1.c` (`WORLDFORGE_C_HOST_PASS`), `android/sample` & `android/settings.gradle.kts` untouched | `D:\tmp\worldforge-iv\evidence\baseline_eidolith_test.log` |
| H03 | PASS | Classic & Continental generators preserved untouched across inline/1/2/4-worker scheduling | `tests/streaming_and_budget.rs` |
| H04 | PASS | Worker pool creation, coalescing, priority upgrade, `cancel_stale`, `dropped_keys` conservation, and full-channel non-blocking shutdown verified | `tests/streaming_and_budget.rs`, `horizon_bench` |
| H05 | PASS | Zero stale/cross-world publications across same-seed twin worlds, session reopen, and delayed completions (`wrong_world_publications=0`) | `tests/streaming_and_budget.rs`, `G_TWINS`, `native/observatory` |
| H06 | PASS | Explicit 10-category RAII `BudgetLedger`, floor rejection (`HARD_FLOOR_BYTES - 1`), runtime shrink, lease pinning. Note: OS RSS uses `/proc/self/status` on Linux (`None` on Windows without external crates) | `tests/streaming_and_budget.rs`, `H_LOW_MEMORY` |
| H07 | PASS | Dirty spill before edit-page eviction, revert-to-baseline removes material record while keeping opaque payload, full 100%-edited region switches cleanly to Dense encoding | `tests/coords_and_codec.rs`, `tests/baseline_limits.rs` |
| H08 | PASS | Legacy `MAX_EDITS` (`262,144`) preserved; `eidolith-horizon` commits and reopens `MAX_EDITS + 1` (`262,145`) distinct changed cells with max 8 cached edit pages | `tests/baseline_limits.rs` |
| H09 | PASS | **1,048,576 distinct changed cells** across 64 distant regions in a Titanic Continental world, verified individually in a **fresh child process** with **0 mismatches** (`5.0 MiB` peak logical mem, `3.01 MiB` disk, `3` startup files) | `D:\tmp\worldforge-iv\evidence\million_edit_write.log`, `million_edit_verify.log` |
| H10 | PASS | 1,024 untouched neighbor cells verified against Continental baseline with **0 mismatches** in the same fresh process | `million_edit_verify.log` |
| H11 | PASS | All 7 fault-injection points (`AfterPageWrite`/`ShortWrite`, `BeforePageSync`/`StorageFull`, `AfterPageSync`, `DuringIndexWrite`, `BeforeRootPublish`, `AfterRootPublish`, `AtDirSync`/`AmbiguousDirSync`) + **5 real subprocess `exit(99)` kills** produce coherent revisions; post-receipt revision always survives | `tests/storage_and_recovery.rs` |
| H12 | PASS | Rejects truncated, bit-flipped CRC, foreign magic, bad version, wrong world/profile/region, duplicate/unsorted indices, unknown materials, and Bedrock edits; distinguishes `AmbiguousReconcileNeeded` | `tests/coords_and_codec.rs`, `tests/storage_and_recovery.rs` |
| H13 | PASS | Second writer receives `ConflictingWriter`; abandoned lock recovers cleanly via `open_recover_lock`; read-only `RecoveryInspector` reports exact damaged `RegionCoord` without auto-replacing terrain | `tests/storage_and_recovery.rs` |
| H14 | PASS | Historical `EWFG` import (idempotent, source hash preserved), representable `EWFG` export (round-trips through original `WorldSession`), oversized refusal (`> MAX_EDITS`), and streamed `EHSA` v1 archive round-trip | `tests/streaming_and_budget.rs` |
| H15 | PASS | Unmodified v1 C host (`WORLDFORGE_C_HOST_PASS`), new C11 consumer (`HORIZON_V2_C11_PASS`, `/W4 /WX`), and staged C++17 consumer (`HORIZON_V2_CPP17_STAGED_PASS`, `/W4 /WX`) linking strictly from `D:\tmp\worldforge-iv\sdk-stage` | Task logs, `native/horizon-client-cpp` |
| H16 | PARTIAL | Hardware Vulkan compute renderer (`RTX 4070 Laptop GPU`) reads live `eidolith_horizon_v2` streamed data with boundary, residency, and missing-tile overlays. Live Win32 swapchain interactive window not yet implemented (headless compute + capture pipeline verified) | `native/observatory`, `contact_sheet.png` |
| H17 | PASS | Hardware Vulkan readback verified: chunk corners, edited seam, same-seed twin isolation, bit-exact cold reopen, and **3 known-bad controls** (swapped material, 1-cell shift, alternate world) | `OBSERVATORY_GPU_READBACK_PASS` |
| H18 | PASS | Standalone `EIDOLITH Horizon Lab` APK built (`com.shamelessabyss.eidolith.horizonlab`, `arm64-v8a`, `minSdk=26`, `targetSdk=35`, zipaligned, debug cert verified, all 3 ELF `LOAD` segments aligned to `0x4000` / 16 KiB) | `D:\tmp\worldforge-iv\android-out\eidolith-horizon-lab-arm64-debug.apk` |
| H19 | UNRUN | Android emulator / live touch runtime tests not executed in this run (no disposable emulator launched to keep shared workstation light) | — |
| H20 | UNRUN | Physical **Pixel 10 Pro Fold (GrapheneOS)** validation pending owner sideload test (no-ADB route below) | — |
| H21 | PASS | All 10 traces (A–J) implemented and executed in `examples/horizon_bench.rs`; before/after optimization results recorded below | `D:\tmp\worldforge-iv\evidence\horizon_bench_opt.log` |
| H22 | PARTIAL | Bounded 5-second `J_LONG_HAUL` soak passed (`884` cycles, flat `385 KiB` peak logical mem, `1,155` disk bytes); 30-minute extended soak available via `--soak-seconds 1800` | `horizon_bench_opt.log` |
| H23 | PASS | Staged SDK (`sdk-stage`) contains only public headers + `eidolith_ffi.lib` and builds `native/horizon-client-cpp` and `native/observatory` with zero Cargo reach-through | `CMakeLists.txt` |
| H24 | PASS | Draft PR targeting `feat/worldforge-discovery`, docs, evidence index, Astra adoption note, and rollback procedure ready | `docs/worldforge-long-horizon.md` |

## 1,048,576-Edit Fresh-Process Verification

```text
WRITE_DONE  count=1048576 attempted=1048576 accepted=1048576 rejected=0 durable_edits=1048576 durable_rev=8 regions=64 cached_pages=8 peak_mem_bytes=5243392 disk_bytes=3158518 ckpt_ms=28.93 total_ms=1698.31
VERIFY_DONE count=1048576 durable_rev=8 startup_files=3 startup_edits=1048576 verified=1048576 mismatches=0 neighbor_checked=1024 neighbor_mismatches=0 cached_pages=8 peak_mem_bytes=5243392 total_ms=1188.85
```
- **3.01 bytes per distinct changed cell** on disk.
- **5.0 MiB** peak controlled engine memory (max **8 of 64** edit pages resident).
- **3 files opened** on cold startup (`STORE_META`, `CURRENT`, active root manifest).

## Performance Lab — Before & After Fixes

Fixes applied after initial benchmark run exposed two real issues:
1. `workers.rs`: `cancel_stale` removed canceled queued jobs from `q.items` without clearing `self.active`, and `try_send` dropped full-channel results without releasing keys in `self.active` (`dropped_keys` conservation fix).
2. `runtime.rs`: `admit_chunk` now protects currently visible chunks from being evicted by speculative prefetch.

| Trace | Before (p95 / max) | After (p95 / max) | Key Observation |
|---|---|---|---|
| `A_QUIET_RIDGE` | idle_reads=0, idle_writes=0, q=0 | idle_reads=0, idle_writes=0, q=0 | Zero background churn when idle |
| `B_CROSSING (lead, w=1)` | 5000.89 ms / 5001.36 ms | **18.92 ms / 63.59 ms** | 264× p95 tail fix |
| `B_CROSSING (sym, w=4)` | 4.60 ms / 5.09 ms (hit 0.543) | 11.78 ms / 19.71 ms (hit 0.156) | Symmetric halo wastes cache slots on traversal |
| `B_CROSSING (lead, w=4)` | 3.33 ms / 3.68 ms (hit 0.691) | **4.11 ms / 4.54 ms (hit 0.720)** | Well inside **8.33 ms (120 Hz)** budget |
| `C_OSCILLATION` | 1.49 ms / 2.04 ms | **1.08 ms / 1.63 ms** | `canceled=84`, `coalesced=34` |
| `D_VERTICAL_SHAFT` | 5000.29 ms / 5000.58 ms | **12.53 ms / 27.88 ms** | 399× p95 tail fix |
| `E_CARTOGRAPHER (LRU)` | fav p50=0.30 / p95=0.49 ms | fav p50=0.47 / p95=0.73 ms (603 evict) | Baseline recency |
| `E_CARTOGRAPHER (SLRU)` | fav p95=**5000.10 ms** | **fav p50=0.34 / p95=0.49 ms** (582 evict) | SLRU 33% faster p95 on favorites |
| `F_EDITOR` (2,048 edits) | 5.22 B/edit, ckpt p95=7.13 ms | 5.22 B/edit, **ckpt p95=5.90 ms** | Compact sparse blobs |
| `G_TWINS` | `wrong_world_publications=0` | `wrong_world_publications=0` | Complete twin isolation |
| `J_LONG_HAUL` (5s) | p95=4.93 ms, peak=394 KiB | p95=13.24 ms, **peak=394 KiB**, disk=1155 B | Flat memory, zero growth |

## Visual Gallery (`D:\tmp\worldforge-iv\evidence\captures\`)

- Backend: **Hardware Vulkan (`NVIDIA GeForce RTX 4070 Laptop GPU`)**
- Contact sheet: `contact_sheet.png` (1568×792, 21,094 bytes) / `contact_sheet.ppm`
  1. `01_vista_coast.ppm` — Continental vista with atmospheric gradient, rim-lit soil ridges, sandy shores, banded strata, caves
  2. `02_detail_before.ppm` — Detail framing across `x = 0` region boundary (gold) and chunk grid (cyan)
  3. `03_detail_after_edit.ppm` — Region-spanning trench, Aetherstone/Obsidian diagonal stair, Sand beacon
  4. `04_residency_overlay.ppm` — Loaded (green) vs dirty swath (amber) overlay
  5. `05_cold_reopen.ppm` — **Bit-exact** post-restart framing after travel 18,000 tiles away & durable close
  6. `06_same_seed_twin.ppm` — Alternate World ID sharing the exact seed (zero edits leaked)

## Android Standalone Artifact (No-ADB Route for Pixel 10 Pro Fold / GrapheneOS)

- **File:** `D:\tmp\worldforge-iv\android-out\eidolith-horizon-lab-arm64-debug.apk`
- **SHA-256:** `D504CA7EA804D93B2C7BB1422589E82BEBCB649C21BB3446C4ADFEDA832CA6D6`
- **Size:** `3,092,695 bytes`
- **Package ID:** `com.shamelessabyss.eidolith.horizonlab` (`versionName = 0.1.0-horizon-lab`, `arm64-v8a`, `minSdk = 26`, `targetSdk = 35`)
- **Debug Cert SHA-256:** `d452c8c4075fbcf8e3ff2eea7406f57632b2793a277b67e561afa7a352c60a81`
- **Alignment:** `zipalign -c 4` exit `0`; all 3 `LOAD` segments in `libeidolith_horizon_lab.so` aligned to `0x4000` (16 KiB).
- **No-ADB install route:** Copy the APK via USB file transfer or local download to GrapheneOS Files, tap to install alongside existing game builds (unique package ID, zero shared storage or permissions), open **EIDOLITH Horizon Lab**, pan/zoom, toggle **Edit** to carve, tap **Save** (confirming durable revision increment), **Reopen**, fold/unfold to verify camera preservation, and tap **Export** to save the sanitized JSON report.

## Future Adoption Note for Astra (Vesperwake)

- **Current status:** Vesperwake v0.0.4 has **zero dependency** on this work and needs no rebase or changes.
- **Opt-in path when ready:** Depend on `eidolith-horizon` (pure safe Rust, zero external deps, MSRV 1.70) or build `eidolith-ffi` with `--features horizon-v2`.
- **Minimal calls:** `open_or_create` → `retarget_view` → `poll_work` → `acquire_view` → `submit_edit_batch` → `request_checkpoint` → `close_durable`.
- **Recommended mobile budget:** `MemoryBudget::mobile_32m()` (32 MiB ceiling, 2 workers, `SegmentedLru`, `LeadingEdgeVelocity`).
- **Smallest disposable experiment:** Open a separate test slot directory inside Vesperwake dev build, copy an existing `EWFG` save via `import_ewfg_snapshot`, and compare chunk stall tails against `WorldSession` before deciding on adoption.
- **Rollback risk:** Zero — omitting `--features horizon-v2` / `eidolith-horizon` restores the exact prior engine binary.
