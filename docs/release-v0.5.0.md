# EIDOLITH v0.5.0 — NOOSPHERE Release Notes

Operation NOOSPHERE advances EIDOLITH from `v0.4.0 — LEVIATHAN` to `v0.5.0 — NOOSPHERE`, preserving `engine/eidolith`'s pure safe Rust (`#![forbid(unsafe_code)]`), zero external dependencies, MSRV `1.70+`, and deterministic CPU reference execution.

## Six New Coordinated Subsystems
1. **CORTEX** (`eidolith::cortex`) — Shared immutable CSR network templates, contiguous per-agent state slabs, generation-checked handles, dense/sparse parity, parallel batching (`1/2/4/8` threads bit-exact), and bounded three-factor reward-modulated Hebbian eligibility-trace learning. Preserves `noosphere_neural` (Q8.8) and `noosphere_learning` (tabular overlay).
2. **HYPERION** (`eidolith::hyperion`) — Long-lived bounded `HyperionExecutor` worker pool (`6.0×` faster than per-call scoped threads at `8t` on `16,384` items with exact hash parity) and 8-phase deterministic `HyperionWorld` with stable 64-bit `EntityId`, atomic cross-chunk migrations, fairness aging, sorted mailboxes, Titanic `4096×4096` addressable worlds, and separate `Full/Reduced/Dormant/RegionalAggregate` accounting. Preserves `parallel.rs` and `agent_budget.rs`.
3. **HEREDITAS** (`eidolith::hereditas` v2 additive) — Versioned `GenomeSchema`, numeric + categorical traits, dominance rules, `NeuralGenomeDescriptor`, asexual/sexual reproduction, `LineageRegistry`, `DiversitySummary`, and `ResearchFitnessHarness`. Preserves v1 `recombine_v1`.
4. **MNEMOSYNE** (`eidolith::mnemosyne`) — Six bounded typed memory banks (working, spatial, associative, episodic, social, skill), strict privacy isolation, range-checked social transfer, `MNM1` v2 codec with legacy `v1 → v2` migration, `BRN1`/`GEN1`/`ENCP` packaging, CRC-32 corruption detection, transactional restore, and cross-platform atomic file commits. Preserves `noosphere_checkpoint.rs`.
5. **BIOSPHERE II** (`eidolith::biosphere_v2`) — Explicit `TopologyMode::{TopDownElevation, SideViewGravity}`, lazy `4096×4096` sparse chunks, exact integer water conservation ledger, double-buffered cross-chunk flux, fire/lava/ice/regrowth, protected structures, sensing queries, `BSP2` sparse delta codec (`8,799 B` invariant across `256²..4096²`), and read-only render snapshots. Preserves `living_terrain.rs` and `cataclysm::frontier::resident`.
6. **SYNAPSE** (`eidolith::synapse`) — Strictly read-only `NeuralSnapshot`, `SimulationTelemetrySnapshot` (`+12.2%` overhead with sampled full hash, exact disabled==enabled state hash parity), bounded `GraphPacket` + LUMEN II `OverlayQuad` projection, `HeatmapPacket`, fixed-capacity `FlightRecorder`, and zero-dependency JSON/CSV exporters. Preserves `sentinel.rs` and `noosphere_telemetry.rs`.

## Additive C11/C++17 SDK & Android ARM64
- Added `eidolith_noosphere_v1.h`, `eidolith_noosphere.hpp`, `engine/eidolith-ffi/src/noosphere_v1.rs`, and conformance tests `noosphere_c_abi.c` / `noosphere_cpp_abi.cpp`.
- Windows MSVC 2022 C11/C++17 & legacy ABI tests pass (note: link `synchronization.lib` for Rust `1.100` `WaitOnAddress`).
- Android ARM64 `libeidolith_ffi.a` cross-compiled with NDK `27.2.12479018`: `HAS_NOOSPHERE_SYMBOL=1`, `HAS_LEVIATHAN_SYMBOL=1`, `HAS_3D_SYMBOLS=0`.

## Honest Limits & External Gates
- Physical Pixel 10 Pro Fold presentation FPS & thermals: **`UNMEASURED`** (no device attached).
- Signed Android Horizon Lab APK: **`BLOCKED`** pending owner keystore password.
- Linux x64 SDK binary: built on GitHub Actions CI (not cross-compiled from this Windows host).
- GPU neural inference: not implemented; deterministic CPU execution is authoritative.
- Full benchmark evidence: [docs/noosphere/NOOSPHERE-BENCHMARKS.md](noosphere/NOOSPHERE-BENCHMARKS.md) and [docs/noosphere/NOOSPHERE-ACCEPTANCE-LEDGER.md](noosphere/NOOSPHERE-ACCEPTANCE-LEDGER.md).
