# NOOSPHERE Compatibility & Consumer Integration Guide

## Backward Compatibility from v0.4.0 LEVIATHAN
- All existing Rust modules in `engine/eidolith/src/` remain intact with unchanged public APIs and behavior.
- All PR #10 Phase 1 modules (`noosphere_neural`, `noosphere_learning`, `agent_budget`, `noosphere_checkpoint`, `noosphere_telemetry`, `hereditas` v1, `cataclysm::frontier::resident`) and commits (`ca14ccc`, `a2b6b67`) are preserved verbatim in history.
- All legacy C ABI headers (`worldforge_v1`, `frame_v1`, `engine_v2`, `runtime_v2`, `horizon_v2`, `cosmogenesis_v4`, `leviathan_v1`) retain unchanged layouts and symbols.
- `eidolith_noosphere_v1.h` and `eidolith_noosphere.hpp` are **strictly additive** and versioned (`EIDOLITH_NOOSPHERE_ABI_VERSION = 1`).
- Windows MSVC static linking against Rust `1.100` `eidolith_ffi.lib` requires `synchronization.lib` (in addition to `ws2_32.lib userenv.lib ntdll.lib bcrypt.lib`).
- Linux x86_64 GCC/Clang static linking against `libeidolith_ffi.a` uses `-ldl -lpthread -lm`.
- Android ARM64 `libeidolith_ffi.a` compiles cleanly with default 2D features (`HAS_NOOSPHERE_SYMBOL=1`, `HAS_RESTORE_SYMBOL=1`, `HAS_LEVIATHAN_SYMBOL=1`, `HAS_3D_SYMBOLS=0`). Link with `-ldl -lm` (no `-lpthread` on Android Bionic) and `-Wl,-z,max-page-size=16384` for 16 KiB ELF alignment.

## Consumer Integration Recipes (Opt-In — Zero Forced Upgrades)

No consumer repository (`DEMIURGE`, `Noema`, `Vesperwake`, `The-Last-Expedition`) has been modified directly. Adopt NOOSPHERE deliberately on your own schedule using the recipes below.

### For Astra — DEMIURGE (currently pinned to LEVIATHAN `v0.4.0`)
- **Omnisphere**: Pair `hyperion::HyperionWorld` (`FidelityTier::Full`/`Reduced`/`Dormant`, `allow_aggregation = false` unless explicitly opted in) with `biosphere_v2::BiosphereWorld` (`TopologyMode::TopDownElevation`, `BioBoundary::Closed`). Use sparse `BSP2` delta snapshots alongside your existing region storage.
- **Anthropos**: Use `cortex::CortexRuntime` with shared CSR templates and `LearningConfig` (`ControllerMode::ActiveLearning`). Feed directional terrain gradients via `biosphere_v2::BiosphereWorld::sense_directional`, harvest via `harvest_vegetation`, and pass the **executed** action into `record_outcome`.
- **Memory & Saves**: Store `MNEMOSYNE` `MNM1` v2 + `BRN1` (including EMA `reward_baseline`/`learn_cursor`) + `GEN1` inside `ENCP` v1 via `pack_noosphere_checkpoint` and `write_checkpoint_atomic`, alongside DEMIURGE's existing DME files.
- **Neural Observatory**: Read `synapse::inspect_agent` + `build_graph_packet` + `to_lumen_overlay_quads` strictly for selected/focused individuals, and throttle full cross-system hashing via `capture_simulation_telemetry_with_options(..., tick % 16 == 0)` to keep overhead around ~5–12%.
- **Reference fixtures**: `engine/eidolith/examples/noosphere_civilization_scenario.rs` (8-seed 5-cohort learning study) & `engine/eidolith/examples/noosphere_consumer_validation.rs` (`CONSUMER_1_DEMIURGE_PASS`).

### For Astra — Vesperwake (vendored `engine/`)
- Keep `vesperwake-adapter`, `living_terrain::LivingTerrainWorld2D`, and `ELT1` untouched (`worldforge` test suite: 7/7 pass).
- Optionally wrap `LivingTerrainWorld2D` in `biosphere_v2::SideViewBiosphereAdapter` (`TopologyMode::SideViewGravity`) to expose unified telemetry and conservation auditing without duplicating side-view physics.
- **Reference fixture**: `noosphere_consumer_validation` (`CONSUMER_3_VESPERWAKE_PASS`).

### For Aliyah — NOEMA (currently pinned to EIDOLITH `0.3.0`)
- Preserve `noema-core`'s custom `nerve`, `experience`, `nursery`, and `frontier_ecology` until deliberately qualified.
- Map organism traits cleanly onto `hereditas::GenomeSchema` (`NumericRange` + `Categorical` + `DominanceRule`) and `NeuralGenomeDescriptor` (decoupled from `CORTEX` internals).
- Track lineages with `LineageRegistry` and measure diversity/drift via `summarize_diversity` (keeping ecological selection clearly separate from `ResearchFitnessHarness`).
- Use `mnemosyne::MemoryStore` with `Provenance::{ObservedFact, InferredEstimate, SocialReport}` and range-checked `transfer_spatial_if_in_range` for bounded cultural/social exchange without accidental omniscience.
- **Reference fixtures**: `engine/eidolith/examples/noosphere_tactical_alife_scenario.rs` & `noosphere_consumer_validation` (`CONSUMER_2_NOEMA_PASS`).

### For The Last Expedition (vendored `0.3.0`)
- Keep deterministic tactical encounter rules authoritative in game code.
- Optionally pass legal-action bitmasks (`available_mask`) into `cortex::CortexRuntime::infer_single` with `FallbackPolicy` so invalid or untrained outputs never violate combat rules.
- **Reference fixture**: `noosphere_consumer_validation` (`CONSUMER_4_TACTICAL_PASS`).

## C11 & C++17 Integration Quickstart (`eidolith_noosphere_v1`)
```c
#include "eidolith_noosphere_v1.h"

EidolithNoosphereConfigV1 cfg = {0};
cfg.abi_version = EIDOLITH_NOOSPHERE_ABI_VERSION;
cfg.struct_size = sizeof(cfg);
cfg.world_seed = 42ULL;
cfg.world_width = 256;
cfg.world_height = 256;
cfg.max_agents = 64;
cfg.max_resident_regions = 32;
cfg.max_dirty_bio_chunks = 16;

EidolithNoosphereHandle* h = eidolith_noosphere_create_v1(&cfg);
/* spawn -> set_water -> infer -> learn -> step -> two-call inspect_edges / encode_checkpoint / restore_checkpoint */
eidolith_noosphere_destroy_v1(h);
```
In C++17, include `eidolith_noosphere.hpp` for the RAII `eidolith::NoosphereRuntime` wrapper (`step()`, `stats()`, `encode_checkpoint()`, `restore_checkpoint()`).
