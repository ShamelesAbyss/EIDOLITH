# NOOSPHERE Compatibility & Consumer Integration Guide

## Backward Compatibility from v0.4.0 LEVIATHAN
- All existing Rust modules in `engine/eidolith/src/` remain intact with unchanged public APIs and behavior.
- All PR #10 Phase 1 modules (`noosphere_neural`, `noosphere_learning`, `agent_budget`, `noosphere_checkpoint`, `noosphere_telemetry`, `hereditas` v1, `cataclysm::frontier::resident`) are preserved verbatim.
- All legacy C ABI headers (`worldforge_v1`, `frame_v1`, `engine_v2`, `runtime_v2`, `horizon_v2`, `cosmogenesis_v4`, `leviathan_v1`) retain unchanged layouts and symbols.
- `eidolith_noosphere_v1.h` and `eidolith_noosphere.hpp` are **strictly additive** and versioned (`EIDOLITH_NOOSPHERE_ABI_VERSION = 1`).
- Windows MSVC static linking against Rust `1.100` `eidolith_ffi.lib` requires `synchronization.lib` (in addition to `ws2_32.lib userenv.lib ntdll.lib bcrypt.lib`).
- Android ARM64 `libeidolith_ffi.a` compiles cleanly with default 2D features (`HAS_NOOSPHERE_SYMBOL=1`, `HAS_LEVIATHAN_SYMBOL=1`, `HAS_3D_SYMBOLS=0`).

## Consumer Integration Recipes (Opt-In — Zero Forced Upgrades)

### 1. DEMIURGE (currently pinned to LEVIATHAN `v0.4.0`)
- **Omnisphere**: Adopt `hyperion::HyperionWorld` (`FidelityTier::Full`/`Reduced`/`Dormant`) + `biosphere_v2::BiosphereWorld` (`TopologyMode::TopDownElevation`, `BioBoundary::Closed`) for multi-region persistent hydrology/fire/ecology with sparse `BSP2` deltas.
- **Anthropos**: Adopt `cortex::CortexRuntime` (shared CSR templates, per-agent plasticity) + `mnemosyne::MemoryStore` (`MNM1` v2 inside `ENCP` v1 alongside DME saves) + `hereditas` v2 lineages.
- **Neural Observatory**: Read `synapse::inspect_agent` + `build_graph_packet` + `to_lumen_overlay_quads` strictly on selected agents.
- Reference example: `engine/eidolith/examples/noosphere_civilization_scenario.rs`.

### 2. NOEMA (currently pinned to EIDOLITH `0.3.0`)
- Map `noema-core`'s organism traits onto `hereditas::GenomeSchema` + `NeuralGenomeDescriptor` while keeping `noema-core`'s custom `nerve`/`experience`/`nursery` intact until deliberately qualified.
- Use `mnemosyne::MemoryStore` with `Provenance` tags for bounded cross-organism social transfers (`transfer_spatial_if_in_range`).
- Reference example: `engine/eidolith/examples/noosphere_tactical_alife_scenario.rs`.

### 3. Vesperwake (vendored `engine/`)
- Keep `vesperwake-adapter`, `living_terrain::LivingTerrainWorld2D`, and `ELT1` untouched.
- Optionally wrap `LivingTerrainWorld2D` via `biosphere_v2::SideViewBiosphereAdapter` (`TopologyMode::SideViewGravity`) for unified telemetry without duplicating side-view physics.

### 4. The Last Expedition (vendored `0.3.0`)
- Keep deterministic encounter rules authoritative in game code.
- Optionally use `cortex::CortexRuntime::infer_single` with masked legal tactical actions (`available_mask`) and `FallbackPolicy` so invalid or untrained outputs never break combat rules.
