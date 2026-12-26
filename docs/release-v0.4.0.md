# EIDOLITH v0.4.0 — LEVIATHAN Release Notes

Operation Leviathan advances EIDOLITH from `v0.3.0 — INFINITUM` to `v0.4.0 — LEVIATHAN` while keeping `engine/eidolith` pure safe Rust (`#![forbid(unsafe_code)]`), zero external dependencies, MSRV `1.70+`, and fully deterministic.

## New Subsystems
1. `eidolith::kinetics_v2` (+ `SpatialGrid` O(1) bucket-linking fix in `kinetic.rs`) — generational SoA 2D physics, swept CCD, slopes, one-way/moving platforms, momentum/impulse, knockback channel, Archimedes buoyancy & drag, XPBD ropes, grappling pendulum, dynamic hitboxes, `EK2V2` codec.
2. `eidolith::projectiles` — bounded generational SoA pool (default `2,048`, max `8,192`) supporting all 13 projectile archetypes concurrently, swept terrain/target CCD, pierce ring, ricochets, homing, block/deflect/parry reflection, terrain-occluded AoE, and 5 formation generators.
3. `eidolith::combat` — 360° directional swept melee arcs with wall LoS occlusion, locomotion-orthogonal readiness, guard/parry/counter, poise/stagger, armor/resistances, fixed-slot statuses & 4 elemental synergies, bounded `CombatEventBuffer`.
4. `eidolith::ecosystem` — tiered SoA AI (`1,000+` entities), vision cones + LoS, hearing, threat tables, pack alerts/flanking, predator/prey, 6 locomotion navigators, budgeted flat-buffer path queue, 1 Hz regional ecology ledger.
5. `eidolith::boss_engine` — multi-stage phase transitions/enrage, connected `SegmentedChainRig`, destructible armor/appendages, flight/guardian/subterranean rigs, `AdaptiveDirector`, guaranteed readable telegraphs and punish openings.
6. `eidolith::living_terrain` — sparse `16×16` dirty-chunk overlay, integer conservation audit, falling granular/gravel arch jam, integer water `0..=1000` + hydrostatic head + waterfalls, lava quenching, combustion/ignition before cooling diffusion, ice hysteresis, waterfall erosion respecting `protected` tiles, vegetation/crystal regen, `ELT1` codec.
7. `eidolith::lumen_v2` + `native/lumen/` — scalable quality tiers, incremental RGB light grid, `8,192`-cap SoA particles, upgraded single-pass shaders preserving 32-byte `PushConstants`, `kMaxOverlayQuads = 16,384`.
8. `eidolith::parallel` — zero-dependency `std::thread::scope` deterministic pool (`1t` vs `8t` bit-exact).
9. `eidolith-ffi::leviathan_v1` — additive `eidolith_leviathan_v1.h` C ABI v1.

## Measured Host Verification (Intel i9-14900HX / NVIDIA RTX 4070 Laptop GPU)
CPU simulation release benchmarks (`cargo run --release --example leviathan_benchmark_suite`):

| Scenario | p50 | p95 | p99 | max |
| --- | ---: | ---: | ---: | ---: |
| `eco_tiered_100` | 12.2 µs | 14.9 µs | 16.8 µs | 53.9 µs |
| `eco_tiered_250` | 43.8 µs | 59.4 µs | 63.9 µs | 85.1 µs |
| `eco_tiered_500` | 132.0 µs | 185.4 µs | 197.3 µs | 233.3 µs |
| `eco_tiered_1000` | 307.9 µs | 634.4 µs | 675.8 µs | 759.2 µs |
| `proj_storm_250` | 42.3 µs | 46.6 µs | 57.0 µs | 138.5 µs |
| `proj_storm_500` | 78.4 µs | 85.5 µs | 93.9 µs | 180.3 µs |
| `proj_storm_1000` | 147.5 µs | 165.9 µs | 169.9 µs | 179.8 µs |
| `proj_storm_2000` | 293.7 µs | 330.6 µs | 344.4 µs | 649.8 µs |
| `proj_storm_4000` | 602.1 µs | 678.9 µs | 1,644.2 µs | 8,351.5 µs |
| `boss_seg_10_rig` | 0.5 µs | 0.6 µs | 0.6 µs | 9.1 µs |
| `living_terrain` (4 reservoirs incl. `(500000, 200)`) | 205.5 µs | 312.1 µs | 388.5 µs | 1,022.7 µs |
| `lumen2_8192+rgb` | 124.8 µs | 298.2 µs | 311.0 µs | 450.7 µs |

- `parallel_determ` (`16,384` items): `1t = 3.950 ms`, `8t = 2.537 ms`, `bit_exact = true`.
- Hardware Vulkan shader module validation & compute readback (`NVIDIA GeForce RTX 4070 Laptop GPU`, Vulkan `1.4.351`): `LUMEN_II_SHADER_PROBE vert_words=587 frag_words=1613 vert_res=0 frag_res=0`; `DESKTOP_VULKAN_COMPUTE_DISPATCH_PASS`.
- MSVC 2022 C ABI tests linked against `eidolith_ffi.lib`: `LEVIATHAN_C_ABI_PASS`, `EIDOLITH C RUNTIME V2 PASS`, `WORLDFORGE_C_HOST_PASS`.
- Android ARM64 `libeidolith_ffi.a`: `28,169,560` bytes, `HAS_LEVIATHAN_SYMBOL=1`, `HAS_3D_SYMBOLS=0`.
- Horizon Lab APK (`android/horizon-lab`, `versionCode = 7`, `versionName = "0.4.0-leviathan"`): `EIDOLITH Horizon Lab-release-unsigned.apk` (`3,289,646` bytes), `zipalign -c -P 16 4` exit `0` (unsigned; QA signing remains `BLOCKED_EXTERNAL` pending host keystore password).
- Physical Android device display FPS (Pixel 10 Pro Fold): `UNMEASURED` (no physical device attached to host).

## Compatibility
- Existing C ABIs (`worldforge_v1`, `frame_v1`, `engine_v2`, `runtime_v2`, `horizon_v2`, `cosmogenesis_v4`) remain backwards-compatible.
- `worldforge_pin.py` ancestor `16680599fc2a2ba5d548c7d02d236edd7c7c2aae` preserved (`ANCESTOR_EXIT=0`).
