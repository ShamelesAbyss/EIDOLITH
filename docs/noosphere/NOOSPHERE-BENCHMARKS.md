# NOOSPHERE Benchmarks — Grand Trials (N01–N08) & LEVIATHAN Regression

- **Host**: Lenovo Legion 7 16IRX9 · Intel Core i9-14900HX (32 logical threads) · 31.8 GiB RAM · NVIDIA RTX 4070 Laptop GPU · Windows 11 Home 26H2
- **Toolchain**: `rustc 1.100.1` / `cargo 1.100.1`, `--release`, MSVC 2022 Community, Android NDK `27.2.12479018`
- **Branch**: `feat/v0.5.0-noosphere` (baseline `df648a1e` + PR #10 `a2b6b67d`)
- **Manifest**: [grand-trials-manifest.json](grand-trials-manifest.json)

> [!IMPORTANT]
> All timings below are **desktop host CPU** measurements. Physical Pixel 10 Pro Fold presentation FPS and thermals remain **`UNMEASURED`** (no physical device attached to host). Do not extrapolate desktop timings to mobile frame pacing.

## Grand Trials Results (`noosphere_grand_trials`)

| Trial | Scenario | Result | Status |
| --- | --- | --- | --- |
| **N01** | `32n` frozen (`100` agents) | p50 `196 µs` · p95 `258 µs` · `64,636 B` (`646 B/agent`) | `PASS` |
| **N01** | `32n` frozen (`500` agents) | p50 `1,003 µs` · p95 `1,129 µs` · `304,636 B` (`609 B/agent`) | `PASS` |
| **N01** | `32n` frozen (`1,000` agents) | p50 `2,025 µs` · p95 `2,367 µs` · `604,636 B` (`604 B/agent`) | `PASS` |
| **N01** | `32n` frozen (`5,000` agents) | p50 `10,370 µs` · p95 `10,597 µs` · `3,004,636 B` (`600 B/agent`) | `PASS` |
| **N01** | `32n` frozen (`10,000` agents) | p50 `20,446 µs` · p95 `23,437 µs` · `6,004,636 B` (`600 B/agent`) | `PASS` |
| **N01** | `32n` active learning (`1,000`, `368` edges) | p50 `7,744 µs` · p95 `10,494 µs` · `3.38 MiB` | `PASS` |
| **N01** | `128n` active learning (`500`, `1,520` edges) | p50 `13,057 µs` · p95 `13,663 µs` · `6.46 MiB` | `PASS` |
| **N01** | `256n` frozen (`1,000`, `3,056` edges) | p50 `15,316 µs` · p95 `15,714 µs` · `2.30 MiB` | `PASS` |
| **N02** | `16,384` items, `1t` | scoped `385 µs` vs persistent pool `407 µs` · hash `b5406d5f7dd723ee` | `PASS` |
| **N02** | `16,384` items, `2t` | scoped `1,457 µs` vs persistent pool `506 µs` · hash parity | `PASS` |
| **N02** | `16,384` items, `4t` | scoped `1,364 µs` vs persistent pool `460 µs` · hash parity | `PASS` |
| **N02** | `16,384` items, `8t` | scoped `2,278 µs` vs persistent pool `377 µs` · hash parity | `PASS` |
| **N03** | 24-gen selection vs neutral control (`pop=32`) | selected mean `0.990` (var `0.0005`) vs control `0.251` (var `0.0013`) · max_gen `17` | `PASS` |
| **N04** | MNEMOSYNE `100` agents | RAM `21,600 B` · encoded `6,442 B` · enc `103 µs` · dec `191 µs` | `PASS` |
| **N04** | MNEMOSYNE `1,000` agents (+ atomic write) | RAM `216,000 B` · encoded `64,042 B` · enc `914 µs` · dec `1,583 µs` | `PASS` |
| **N04** | MNEMOSYNE `10,000` agents | RAM `2,160,000 B` · encoded `640,042 B` · enc `9,280 µs` · dec `14,747 µs` | `PASS` |
| **N05** | BIOSPHERE II `256²`..`4096²` (`16,777,216` addressable) | `2` resident chunks, `2` dirty, `355–465 µs` / 16 ticks, `8,799 B` sparse delta, **0 water drift** | `PASS` |
| **N06** | SYNAPSE overhead (`64` agents × `64` ticks, hash every 16t) | disabled `11,619 µs` vs enabled `13,035 µs` (**+12.2%**), **exact hash parity** | `PASS` |
| **N07** | Integrated `256` agents (`128` Full + `64` Reduced + `64` Dormant, `0` Aggregated) | `64` ticks, `9,472` decisions, `31.13 ms` (**304,231 decisions/s**) | `PASS` |
| **N08** | 3s continuous soak | `98,501` ticks, `water_drift = 0` | `PASS` |
| **N08** | Physical Pixel 10 Pro Fold FPS / thermals | No physical device attached | `UNMEASURED` |

> **Honest Consumer Scenario Finding**: In `noosphere_civilization_scenario` (80 ticks, 48 agents), the short random-initialized neural cohort gained `36` energy vs the deterministic patrol baseline's `1,970` energy, while producing bit-exact replay hashes (`943a2312ca7f378a`) and measurable weight plasticity (`dL1 = 2.7179`). Short-horizon random exploration does not automatically outperform hand-crafted heuristics without sufficient training horizon or evolved priors; the controlled multi-seed bandit fixture in `cortex.rs` specifically verifies that online learning beats a frozen policy and adapts after an environment flip.

## Same-Host LEVIATHAN Regression Check (`leviathan_benchmark_suite`)

| Scenario | Baseline (`v0.4.0` + PR #10) | Post-NOOSPHERE (`v0.5.0`) | Status |
| --- | ---: | ---: | --- |
| `eco_tiered_100` (p50) | `12.2 µs` (hist.) / `11.2 µs` | `12.1 µs` | `PASS` |
| `eco_tiered_1000` (p50) | `307.9 µs` (hist.) / `291.3 µs` | `300.0 µs` | `PASS` |
| `proj_storm_1000` (p50) | `147.5 µs` (hist.) / `166.1 µs` | `152.9 µs` | `PASS` |
| `proj_storm_4000` (p50) | `602.1 µs` (hist.) / `637.8 µs` | `623.6 µs` | `PASS` |
| `boss_seg_10_rig` (p50) | `0.5 µs` | `0.5 µs` | `PASS` |
| `living_terrain` (p50) | `205.5 µs` (hist.) / `199.3 µs` | `195.3 µs` | `PASS` |
| `lumen2_8192+rgb` (p50) | `124.8 µs` (hist.) / `125.2 µs` | `124.7 µs` | `PASS` |
| `parallel_determ` (1t / 8t) | `3.932 ms` / `2.438 ms` (exact) | `4.241 ms` / `2.803 ms` (exact) | `PASS` |

## Optimization Notes
- Initial N06 measured `+94.2%` overhead because `capture_simulation_telemetry` recomputed full cross-system FNV-1a hashes on every tick. Adding `capture_simulation_telemetry_with_options(..., include_full_hash)` reduced per-tick overhead to **`+12.2%`**.
- `HyperionExecutor` eliminated per-call `std::thread::scope` spawn/join overhead, cutting `16,384`-item `8t` latency from **`2,278 µs` (scoped)** to **`377 µs` (persistent pool)** — a **6.0× improvement** on this host.
- Pre-existing `clippy` lint in `src/worldforge/cosmogenesis/eval.rs:193` (`eq_op`) was left untouched to preserve LEVIATHAN files verbatim.
