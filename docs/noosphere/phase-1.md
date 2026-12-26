# NOOSPHERE · Phase 1 integration contract

Target: EIDOLITH v0.5.0. Baseline: released v0.4.0 LEVIATHAN, `df648a1e032a4903f7773ceb5f142f5d1baca695`. Phase 1 is an opt-in Rust foundation. It does not change existing engine defaults, save formats, Vulkan rendering paths, or consumer packages.

## Six systems, one boundary

| System | Engine responsibility | First exit criterion |
| --- | --- | --- |
| CORTEX | Bounded fixed-point neural inference and explicit recurrent state. | Masked action selection, independent brain state, replay-equivalent integer outputs, malformed-input checks. |
| HYPERION | Budget work on stable simulation identifiers, independent of render frames. | Deterministic due sets, progress under a budget, observable backlog and overflow. |
| HEREDITAS | Deterministic inheritance and mutation of numeric game traits. | Seeded fixtures covering clone, zero-mutation and bounded recombination; no game-specific phenotypes. |
| MNEMOSYNE | Versioned checkpoints and canonical replay records for bounded engine state. | Reject corruption and unreasonable inputs before exposure; checkpoint/replay contracts tested without changing legacy saves. |
| BIOSPHERE II | Advance resident fields from coherent neighbors and publish them as one simulation epoch. | Cross-seam result independent of iteration order and work slicing; no partial epoch visible. |
| SYNAPSE | Report actual inputs, decisions, counts and performance, with no data when no measurement exists. | Bounded capture and correct separation of simulation, render and device-present evidence. |

The engine takes seeds, fixed inputs, and numeric rule policies. Games own action semantics, ecology, civilization, rewards, and UI. Neither render visibility nor GPU timing directly selects simulation outcomes. An adaptive performance policy can change presentation quality or pace wall-clock work, but a deterministic replay requires the same discrete policy inputs as the original.

## Integration and verification order

1. Ship small independent proofs under one reviewable engine branch. Keep core safe, dependency-free and MSRV-compatible. Keep stable engine and Android clients on their currently pinned revision.
2. Connect the proofs in one headless replay: evaluate a controller, apply a chosen action, observe the resulting decision, checkpoint, restore, and run the same suffix. Negative controls must change meaningful simulation outcomes, not just diagnostics. Test shuffled work completion before promising worker-count invariance.
3. Bring a DEMIURGE fixture across the boundary without a second writable simulation. Demonstrate that a real actor changes behavior after an actual game outcome, then survives unload/reload and restart. An off-device fixture is not a shipped feature.
4. Profile with camera off-world, many unloaded regions, and bounded resident activity. Report addressable dimensions separately from resident chunks, active agents, update cadence, save size, and CPU/RSS. A 4096×4096 address space is not evidence that all 16,777,216 tiles can run at full fidelity concurrently.
5. Add an engine ABI only for measured consumer needs. Use a separate versioned header, fixed-width caller-sized structures, and separate capability and implementation proof. Do not add unowned pointers, alter existing ABI layouts, or couple Vulkan surface lifecycle to simulation persistence.
6. Publish version and claims only after release gates. Per-agent learning, dormant-region semantics, lineage tracking, multi-worker parity, ARM64 device thermals, sustained frame timing and Vulkan evidence must each be tested before the corresponding claim.

Physical Fold results, production Android releases, and behavior in NOEMA or Vesperwake are out of scope for the initial engine patch.
