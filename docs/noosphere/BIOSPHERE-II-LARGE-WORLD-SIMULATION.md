# BIOSPHERE II — Persistent Large-World Environmental Simulation

Module: `engine/eidolith/src/biosphere_v2.rs` (preserves `living_terrain.rs` and `cataclysm::frontier::resident`).

## Explicit Topology Policies
- **`TopologyMode::TopDownElevation`** (`BiosphereWorld`): sparse `16×16` chunks addressable up to `4096×4096` (`16,777,216` cells = `65,536` chunks). Unmodified cells are derived lazily by `derive_cell(seed, wx, wy)` with zero RAM overhead.
- **`TopologyMode::SideViewGravity`** (`SideViewBiosphereAdapter`): thin adapter composing directly with `living_terrain::LivingTerrainWorld2D`, preserving side-view gravity semantics and `ELT1` codecs with zero duplicated simulation rules.

## Physics, Conservation & Ecology
- Double-buffered water outflow deltas guarantee order-independent cross-chunk seam transfers.
- Exact integer milli-unit `ConservationLedger`:
  `expected_water = initial_water + rain_added - evap_removed - boundary_outflow - quenched_water`.
- Fire/combustion spread respects `BIO_FLAG_PROTECTED` and wet tiles; wind bias comes from per-chunk `MacroClimateCell`.
- Lava-water quenching accounts quenched water, lava, and produced steam explicitly.
- Temperature clamping & freeze/thaw hysteresis (`-2.0 °C` / `+3.0 °C`) prevent runaway thermal oscillation.
- Local read-only sensing query `sense_neighborhood(cx, cy, radius, max_wade_water)` feeds directly into CORTEX agents.
- Sparse delta codec `BSP2` persists only modified chunks + ledgers + tick clock (8,799 bytes for a 2-chunk river seam regardless of `256²` vs `4096²` addressable map size).
- `capture_render_snapshot` is strictly `&self` (never mutates or advances simulation).
