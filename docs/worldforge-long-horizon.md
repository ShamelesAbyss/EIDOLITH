# WorldForge IV — The Long Horizon

Opt-in streaming runtime, bounded paged edit overlay, and transactional multi-region persistence for EIDOLITH.

> **Isolation Contract:** All Horizon functionality lives in the opt-in crate `engine/eidolith-horizon`, optional feature `horizon-v2` on `engine/eidolith-ffi`, standalone `native/horizon-client-cpp`, standalone `native/observatory`, and standalone `android/horizon-lab`. Existing `eidolith` defaults, `WorldSession`, `MAX_EDITS` (`262,144`), `WorldForgeV1` ABI, and `android/sample` are unchanged.

## Quick Verification Commands

```powershell
# Isolated outputs (keep checkout clean)
$env:CARGO_TARGET_DIR = 'D:\tmp\worldforge-iv\cargo-target'
$env:CARGO_BUILD_JOBS = '8'

# 1. Core Horizon tests (coords, codec, storage faults, child crash kills, streaming, migration)
cargo test --manifest-path engine/eidolith-horizon/Cargo.toml --release

# 2. 1,048,576-edit fresh-process verification (write + independent cold reopen verify)
cargo build --manifest-path engine/eidolith-horizon/Cargo.toml --release --example million_edit_verify
.\D:\tmp\worldforge-iv\cargo-target\release\examples\million_edit_verify.exe write  D:\tmp\worldforge-iv\stores\m1 1048576
.\D:\tmp\worldforge-iv\cargo-target\release\examples\million_edit_verify.exe verify D:\tmp\worldforge-iv\stores\m1 1048576

# 3. Performance Lab traces A–J
cargo run --manifest-path engine/eidolith-horizon/Cargo.toml --release --example horizon_bench -- --out D:\tmp\worldforge-iv\stores\bench --soak-seconds 3
```

## Smallest Complete Host (C ABI v2)

```c
#include "eidolith_horizon_v2.h"

EidolithHorizonOpenDescV2 desc = {0};
desc.struct_size = sizeof(desc);
desc.abi_version = EIDOLITH_HORIZON_V2_ABI_VERSION;
desc.profile = EIDOLITH_HORIZON_V2_PROFILE_CONTINENTAL;
desc.size_index = 6; /* Titanic */
desc.seed = 20261220;
desc.world_id[0] = 0x51;
desc.worker_count = 2;
desc.prefetch_rings = 1;
desc.eviction_policy = 1;   /* Segmented LRU */
desc.prefetch_strategy = 1; /* LeadingEdgeVelocity */
desc.store_root_utf8 = "./worlds";
desc.budget.struct_size = sizeof(desc.budget);
desc.budget.abi_version = EIDOLITH_HORIZON_V2_ABI_VERSION;
desc.budget.total_bytes = 32ULL * 1024ULL * 1024ULL;
desc.budget.max_resident_chunks = 64;
desc.budget.max_edit_pages = 16;
desc.budget.max_dirty_bytes = 8ULL * 1024ULL * 1024ULL;
desc.budget.max_leases = 4;
desc.budget.max_in_flight_bytes = 4ULL * 1024ULL * 1024ULL;
desc.budget.max_ready_bytes = 4ULL * 1024ULL * 1024ULL;

EidolithHorizonV2 *h = NULL;
eidolith_horizon_v2_open(&desc, &h);
EidolithHorizonRectV2 view = {-32, 1200, 31, 1263};
eidolith_horizon_v2_retarget(h, view, NULL);
eidolith_horizon_v2_poll(h, 64, NULL);
eidolith_horizon_v2_checkpoint(h, NULL);
eidolith_horizon_v2_close_durable(h);
```

## Versioned Storage Specification

### 1. Store Directory Layout (`EHS1` v1)
`<root>/ehs1-<world_id_hex>-s<seed_hex>-p<profile>-sz<size>/`
- `STORE_META` (48 bytes): immutable world identity header (`EHS1`, format `u16`, profile `u16`, gen_ver `u16`, `world_id[16]`, `seed`, `size`, CRC-32).
- `CURRENT` (20 bytes): atomically replaced commit marker (`EHCR`, active `revision: u64`, `root_crc: u32`, `root_len: u32`).
- `roots/rev_<rev:016x>.ehroot`: immutable checksummed index (`EHRT` header + sorted 28-byte entries mapping `(rx, ry) -> (gen, byte_len, edit_count, crc32)`).
- `pages/r_<rx>_<ry>_g<gen:016x>.ehpg`: immutable generation-addressed page blobs (never overwritten in place).
- `writer.lock`: exclusive writer lock created with `O_CREAT|O_EXCL` (`create_new(true)`).

**Startup Guarantee:** `open` reads only `STORE_META`, `CURRENT`, and the single active root file (**≤ 3 files total**), never walking `pages/` or reading edit blobs eagerly.

### 2. Page Blob Format (`EHPG` v1)
- Fixed 64-byte header (`EHPG`, format `u16`, profile `u16`, gen_ver `u16`, encoding `u8`, world identity, `rx`, `ry`, `revision`, `body_len`, IEEE `crc32`).
- **Sparse (`0`)**: `count: u32` + sorted `(local_idx: u16, matter: u8)` records (used when `count <= 21,844`).
- **Dense (`1`)**: flat `65,536`-byte grid (`0xFF` = unmodified baseline, `0..=9` = edited `Matter`). Guarantees a **100%-edited `256x256` region** always fits in `65,600` bytes without dropping edits.
- **Opaque Payloads (`2`/`3`)**: optional bounded provenance records `(local_idx, tag, len, bytes)` preserved even if visible material reverts to baseline.
- `Bedrock` (`10`) edits are forbidden. Unknown material IDs, duplicate/unsorted indices, mismatched world/profile/region, bad versions, truncated/trailing bytes, and CRC failures are strictly rejected.

### 3. Streamed Archive Format (`EHSA` v1)
- 48-byte header (`EHSA`, version, profile, world key, durable revision, region count) followed by length-prefixed, CRC-checked `EHPG` blobs. Used when worlds exceed legacy `EWFG` `MAX_EDITS` (`262,144`).

## Thread Affinity, Durability & Recovery

- **Thread Affinity:** All `HorizonRuntime` and C ABI v2 handle calls run on one owner thread without overlapping calls. Background workers execute only immutable chunk preparation and never touch live views or storage directly.
- **Durability Contract:**
  - Every page blob and root manifest is written and synced via `sync_all()` before `CURRENT` is atomically replaced via rename.
  - On Unix, the parent directory is synced afterward; if directory sync fails *after* `CURRENT` replacement, commit returns `CommitOutcome::AmbiguousReconcileNeeded` (`-14`) so callers reopen and reconcile durable state before retrying.
  - On Windows NTFS, `std::fs::rename` calls `MoveFileExW(..., MOVEFILE_REPLACE_EXISTING)` and individual file `sync_all()` flushes data/metadata.
- **Crash & Lock Recovery:**
  - A second live writer receives `ConflictingWriter` (`-9`).
  - After a hard crash, `open_recover_lock` (`recover_stale_lock = 1`) explicitly clears the abandoned `writer.lock` and opens the last coherent revision pointed to by `CURRENT`.
  - `RecoveryInspector` defaults to strictly **read-only** with quick (manifest-only) and full (every referenced page blob) modes, progress callback, and cancellation. Damaged pages are reported by exact `RegionCoord` and expected revision and are **never** silently replaced with pristine terrain.
- **Garbage Collection:** `collect_garbage(max_deletes)` removes obsolete pages and roots incrementally while protecting the active root and all pinned history revisions.

## Known Limits & Rollback
- Physical device verification on Pixel 10 Pro Fold (GrapheneOS) is pending owner testing.
- Process RSS reporting uses `/proc/self/status` on Linux; Windows returns `None` without external crates (logical engine accounting is always exact on all platforms).
- **Rollback:** Disable `--features horizon-v2` (or omit `eidolith-horizon`). No existing `eidolith` API, default feature, `WorldForgeV1` symbol, or `android/sample` file was altered.
