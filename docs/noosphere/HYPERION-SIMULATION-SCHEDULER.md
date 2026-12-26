# HYPERION — Massive-Scale Deterministic Simulation Infrastructure

Module: `engine/eidolith/src/hyperion.rs` (preserves `parallel.rs` and `agent_budget.rs`).

## `HyperionExecutor` (Persistent Worker Pool)
- Long-lived `std::thread` pool (`1..=16` configurable workers, zero per-tick thread creation).
- Bounded queue returning `HyperionError::QueueFull` under backpressure; supports `cancel_pending()` / `clear_cancel()`, RAII `BatchChunkGuard` panic-unwind ordering (guaranteeing `WorkerPanicked` classification and preventing condvar deadlock), and full-generation `recover_workers()`.
- `map_indexed_deterministic` and zero-clone `map_shared_deterministic` sort chunk results by starting index before merge, guaranteeing bit-exact parity across `1/2/4/8` workers.

## `HyperionWorld` (8-Phase Deterministic Engine)
1. `InputCommands`
2. `ImmutableObservation`
3. `Decisions`
4. `ProposedWrites`
5. `DeterministicConflictResolution` (moves sorted by `(entity, x, y)`, mailboxes sorted by `(tick, src_region, src_entity, seq)`)
6. `CommittedState` (atomic, exactly-once cross-chunk migrations)
7. `PostStepEvents`
8. `ReadOnlySnapshotPublication`

## World Scale, Fairness & Fidelity
- Addressable worlds validated up to `4096 × 4096` cells (`16,777,216` cells = `65,536` `16×16` chunks) with checked bounds and `BoundaryPolicy::{Clamp, Wrap}`.
- Stable 64-bit `EntityId` independent of transient slice indices.
- `select_fair_regions()` ages waiting regions (`starvation_age`) so busy areas never starve off-screen regions.
- `FidelityTier::{Full, Reduced, Dormant, RegionalAggregate}` keeps individual identity/neural/memory state intact on `Reduced`/`Dormant`. `RegionalAggregate` requires explicit `allow_aggregation = true` and is always reported separately from individual entity counts.
- `advisory_camera_hint` never affects authoritative state or `state_hash()`.
