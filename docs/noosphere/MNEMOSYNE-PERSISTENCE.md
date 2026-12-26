# MNEMOSYNE — Bounded Memory, Experience & Durable State

Module: `engine/eidolith/src/mnemosyne.rs` (builds cleanly on `noosphere_checkpoint.rs` `ENCP` v1).

## Six Bounded Typed Memory Banks
1. `WorkingMemory` (`WorkingEntry`: tick, goal_id, priority, signal)
2. `SpatialMemory` (`SpatialRecord`: cell_x/y, tag_id, confidence, observed/expiry tick, `Provenance::{ObservedFact, InferredEstimate, SocialReport}`, priority)
3. `AssociativeMemory` (`AssociationRecord`: stimulus_id, action_id, mean_outcome, count, confidence)
4. `EpisodicMemory` (`EpisodeRecord`: tick, kind_id, cell_x/y, other_actor, valence, significance)
5. `SocialMemory` (`SocialRecord`: other_actor, interactions, positive/negative, trust, last_tick)
6. `SkillMemory` (`SkillRecord`: skill_id, version, proficiency, last_tick)

All banks use typed IDs, explicit per-agent & population caps (`MemoryBudgetConfig`), and deterministic tie-break eviction (lowest priority → oldest tick → lowest key). `read_owned(requester, target)` enforces strict privacy isolation; cross-agent sharing uses explicit range-checked `transfer_spatial_if_in_range`.

## Persistence & Security
- **`MNM1` Codec**: v2 current format + automatic read-time migration from legacy `MNM1` v1 (assigns default `skill_cap = 4`).
- **Framing**: `BRN1` (CORTEX brain snapshots), `GEN1` (HEREDITAS genomes), `MNM1` (memories) packaged inside `ENCP` v1 sections (`pack_noosphere_checkpoint`). Zero raw pointers or transient slot indices persisted.
- **Validation**: Checked integer arithmetic, hard byte caps (`MNEMOSYNE_MAX_BYTES = 32 MiB`), finite float validation, and IEEE CRC-32 checksums (accidental corruption detection — NOT cryptographic authenticity).
- **Transactional Restore**: `restore_memory_store_transactional` decodes and validates completely before swapping target state; errors leave live state untouched.
- **Cross-Platform Atomic Write**: `write_checkpoint_atomic` writes temp file in the destination directory, calls `sync_all()`, and atomically renames.
