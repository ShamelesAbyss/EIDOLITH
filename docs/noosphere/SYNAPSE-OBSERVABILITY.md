# SYNAPSE — Neural, Ecological & Simulation Observability

Module: `engine/eidolith/src/synapse.rs` (complements `sentinel.rs` and `noosphere_telemetry.rs`).

## Read-Only Guarantees
- All inspection functions accept immutable references (`&CortexRuntime`, `&HyperionWorld`, `&MemoryStore`, `&BiosphereWorld`).
- Verified in N06 and unit test `diagnostics_parity_and_bounded_flight_recorder`: identical authoritative state hashes with SYNAPSE disabled vs enabled.
- `capture_simulation_telemetry_with_options(..., include_full_hash)` skips full cross-system hashing on high-frequency ticks to keep measured overhead low (`+12.2%` when inspecting + sampling every tick in N06, vs `+94.2%` when hashing the entire world every tick).

## Packets & Exports
- `NeuralSnapshot`: exact inputs, hidden activations, output scores, `proposed_action` vs `executed_action`, last reward, L1 weight delta, capped `sampled_edges` (`<= 256`), memory record count, and optional lineage/generation.
- `GraphPacket` + `to_lumen_overlay_quads`: projects node/edge activations directly into LUMEN II overlay quads (`<= 16,384`).
- `HeatmapPacket`: bounded `<= 64×64` environmental intensity grid.
- `FlightRecorder`: fixed-capacity ring (`<= 4,096` records) with zero unbounded growth.
- Zero-dependency `export_telemetry_json` and `telemetry_csv_header` / `export_telemetry_csv_row`. Unmeasured fields (`gpu_timestamp_us`, `present_fps_measured`) emit explicit `null` rather than invented numbers.
