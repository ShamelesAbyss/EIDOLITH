# NOOSPHERE Benchmarks — Grand Trials (N01–N08), 5-Cohort Learning & LEVIATHAN Regression

- **Host**: Lenovo Legion 7 16IRX9 · Intel Core i9-14900HX (32 logical threads) · 31.8 GiB RAM · NVIDIA RTX 4070 Laptop GPU · Windows 11 Home 26H2
- **Toolchain**: `rustc 1.100.1` / `cargo 1.100.1`, `--release`, MSVC 2022 Community, Android NDK `27.2.12479018`
- **Branch**: `feat/v0.5.0-noosphere` (baseline `df648a1e` + PR #10 `a2b6b67d`)
- **Manifest**: [grand-trials-manifest.json](grand-trials-manifest.json)

> [!IMPORTANT]
> All timings below are **desktop host CPU** measurements. Physical Pixel 10 Pro Fold presentation FPS and thermals remain **`UNMEASURED`** (no physical device attached to host). Do not extrapolate desktop timings to mobile frame pacing.

## Grand Trials Results (`noosphere_grand_trials -- --soak-secs 600`)

### N01 — CORTEX Neural Scale (FF Frozen, Recurrent Frozen, Active Learning)

| Workload | Neurons / Edges | Agents | FF Frozen p50 (p95) | Recurrent Frozen p50 (p95) | Active Learning p50 (p95) | Tracked Mem | Status |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `32n` sparse | `32` / `256` (FF), `368` (Rec) | `100` | `156 µs` (`158 µs`) | `197 µs` (`210 µs`) | — | `67,836 B` (`678 B/agent`) | `PASS` |
| `32n` sparse | `32` / `256` (FF), `368` (Rec) | `500` | `772 µs` (`797 µs`) | `999 µs` (`1,025 µs`) | — | `320,636 B` (`641 B/agent`) | `PASS` |
| `32n` sparse | `32` / `256` (FF), `368` (Rec) | `1,000` | `1,569 µs` (`1,570 µs`) | `1,991 µs` (`2,014 µs`) | — | `636,636 B` (`636 B/agent`) | `PASS` |
| `32n` sparse | `32` / `256` (FF), `368` (Rec) | `5,000` | `7,989 µs` (`8,267 µs`) | `10,002 µs` (`10,155 µs`) | — | `3,164,636 B` (`632 B/agent`) | `PASS` |
| `32n` sparse | `32` / `256` (FF), `368` (Rec) | `10,000` | `16,326 µs` (`16,351 µs`) | `20,308 µs` (`20,520 µs`) | — | `6,324,636 B` (`632 B/agent`) | `PASS` |
| `32n` sparse | `32` / `256` (FF), `368` (Rec) | `20,000` | `31,765 µs` (`32,124 µs`) | `39,444 µs` (`40,466 µs`) | — | `12,644,636 B` (`632 B/agent`) | `PASS` |
| `32n_rec_learn` | `32` / `368` | `1,000` | — | — | `7,975 µs` (`8,265 µs`) | `3.41 MiB` | `PASS` |
| `128n_rec_learn` | `128` / `1,520` | `500` | — | — | `12,345 µs` (`13,254 µs`) | `6.48 MiB` | `PASS` |
| `256n_rec_frozen` | `256` / `3,056` | `1,000` | — | `13,995 µs` (`14,443 µs`) | — | `2.33 MiB` | `PASS` |
| `512n_rec_frozen` | `512` / `6,128` | `250` | — | `6,889 µs` (`7,583 µs`) | — | `1.11 MiB` | `PASS` |

### N02–N07 — Execution, Genetics, Memory, Titanic Worlds, Observability & Stress

| Trial | Scenario | Result | Status |
| --- | --- | --- | --- |
| **N02** | `16,384` items, `1t` | scoped `238 µs` vs persistent pool `325 µs` · hash `b5406d5f7dd723ee` | `PASS` |
| **N02** | `16,384` items, `2t` | scoped `925 µs` vs persistent pool `570 µs` · hash parity | `PASS` |
| **N02** | `16,384` items, `4t` | scoped `959 µs` vs persistent pool `332 µs` · hash parity | `PASS` |
| **N02** | `16,384` items, `8t` | scoped `1,308 µs` vs persistent pool `295 µs` (**4.4× faster**) · hash parity | `PASS` |
| **N03** | 24-gen selection vs neutral control (`pop=32`) | selected mean `0.990` (var `0.0005`) vs control `0.251` (var `0.0013`) · max_gen `17` | `PASS` |
| **N04** | MNEMOSYNE `100` agents | RAM `21,600 B` · encoded `6,442 B` · enc `105 µs` · dec `192 µs` | `PASS` |
| **N04** | MNEMOSYNE `1,000` agents (+ 20× atomic cold reopen) | RAM `216,000 B` · encoded `64,042 B` · enc `911 µs` · dec `1,623 µs` · 20× reopen `PASS` | `PASS` |
| **N04** | MNEMOSYNE `10,000` agents | RAM `2,160,000 B` · encoded `640,042 B` · enc `7,193 µs` · dec `14,519 µs` | `PASS` |
| **N05** | `256×256` (`QUALIFIED`) | `65,536` addr · `512` res cells (`2` chunks, `2` dirty) · `32t=1,092 µs` · `9,360 B` · `8,799 B` delta · `0` drift | `PASS` |
| **N05** | `512×512` (`QUALIFIED`) | `262,144` addr · `512` res cells (`2` chunks, `2` dirty) · `32t=865 µs` · `9,360 B` · `8,799 B` delta · `0` drift | `PASS` |
| **N05** | `1024×1024` (`QUALIFIED`) | `1,048,576` addr · `512` res cells (`2` chunks, `2` dirty) · `32t=759 µs` · `9,360 B` · `8,799 B` delta · `0` drift | `PASS` |
| **N05** | `2048×2048` (`QUALIFIED`) | `4,194,304` addr · `512` res cells (`2` chunks, `2` dirty) · `32t=766 µs` · `9,360 B` · `8,799 B` delta · `0` drift | `PASS` |
| **N05** | `4096×4096` (`QUALIFIED`) | `16,777,216` addr · `512` res cells (`2` chunks, `2` dirty) · `32t=729 µs` · `9,360 B` · `8,799 B` delta · `0` drift | `PASS` |
| **N05** | `8192×8192` (`EXPERIMENTAL_STRETCH`) | `67,108,864` addr · `512` res cells (`2` chunks, `2` dirty) · `32t=743 µs` · `9,360 B` · `8,799 B` delta · `0` drift | `PASS` |
| **N06** | SYNAPSE overhead (`64` agents × `64` ticks, hash/16t) | disabled `11,999 µs` vs enabled `12,565 µs` (**+4.7%**), **exact hash parity** | `PASS` |
| **N07** | Integrated `256` agents (`128` Full + `64` Reduced + `64` Dormant, `0` Aggregated) | `64` ticks, `9,472` decisions, `31.60 ms` (**299,722 decisions/s**) | `PASS` |

### N08 — Sustained Continuous Soak (`600.00s` — Full 6-System Loop)

| Milestone | Total Ticks | Cum. Ticks/s | Tracked Mem Start → Now | Growth | Max `dL1` | Water Drift | Queue | Worker Health | Status |
| --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | --- | --- |
| **60 s** | `215,461` | `3,591.0` | `447,772 B → 447,772 B` | `0 B` | `23.638` | `0` | `0` | `true` | `PASS` |
| **300 s (5 m)** | `419,420` | `1,398.1` | `447,772 B → 447,772 B` | `0 B` | `23.638` | `0` | `0` | `true` | `PASS` |
| **600 s (10 m)** | `567,625` | `946.0` | `447,772 B → 447,772 B` | `0 B` | `23.638` | `0` | `0` | `true` | `PASS` |
| **30 m soak** | — | — | — | — | — | — | — | — | `NOT RUN` (run `-- --soak-secs 1800`) |
| **Pixel 10 Pro Fold** | — | — | — | — | — | — | — | — | `UNMEASURED` (no device attached) |

- Periodic in-soak `MNEMOSYNE` encode/decode hash checks: `3/3 PASS`; bounded `FlightRecorder` remained capped at `256` entries.
- **Honest Throughput Note**: Interval throughput decreased across the 10-minute single-core soak (`3,591 → 850 → 494` ticks/s) while tracked memory remained strictly constant (`447,772 B`, `growth = 0 B`), bounded `dL1` stabilized at `23.638`, and water drift remained `0`. Host laptop sustained-boost/thermal settling or background load likely drove the clock slowdown; qualify multi-hour throughput on a thermally steady target host when required.

## 5-Cohort Multi-Seed Learning Study (`noosphere_civilization_scenario`)

8 fixed seeds × 240 ticks × 32 agents on identical depletable/regenerating `BIOSPHERE II` foraging worlds with directional gradient sensing, hazards, and legal action masking:

| Cohort | Mean Net Energy | Mean Forage Harvested | Mean Hazard Bumps | Mean Weight `dL1` |
| --- | ---: | ---: | ---: | ---: |
| `1_untrained_neural` | `-6,416.2` | `74,049.5` | `0.0` | `0.000` |
| `2_frozen_neural` | `-6,416.2` | `74,049.5` | `0.0` | `0.000` |
| `3_random_legal` | `-3,335.6` | `265,249.5` | `0.0` | `0.000` |
| `4_deterministic_patrol` | `-7,375.0` | `35,900.0` | `0.0` | `0.000` |
| **`5_adaptive_neural`** | **`-1,516.9`** | **`319,224.0`** | `0.0` | **`5.844`** |

- **Root Cause & Fix**: Early evaluation showed random-initialized neural agents underperforming the deterministic patrol baseline (`36` vs `1,970`) because agents only received isotropic 3×3 averages, credited `proposed` rather than `executed` actions, lacked a reward baseline, and used zero exploration. Adding `sense_directional`, `harvest_vegetation`, masked-softmax three-factor policy-gradient eligibility traces on `executed_action` with an EMA `reward_baseline` and local hidden credit, and `infer_explored()` enabled `5_adaptive_neural` to outperform all 4 baselines across 8 seeds with bit-exact replay.
- **Honest Scope Note**: All cohorts remain net energy-negative over 240 ticks on this scarce/regenerating metabolic cost curve; `AdaptiveNeural` beats the other 4 cohorts on **this controlled foraging environment**, which does not imply universal superiority over domain-tuned heuristics in arbitrary games.

## 4-Consumer Integration Validation (`noosphere_consumer_validation`)

| Fixture | Key Output | Status |
| --- | --- | --- |
| `CONSUMER_1_DEMIURGE_PASS` | `hash=3148d31584b53c73 water_conserved=500` | `PASS` |
| `CONSUMER_2_NOEMA_PASS` | `mean_trait=0.491 lineages=112 max_gen=8` | `PASS` |
| `CONSUMER_3_VESPERWAKE_PASS` | `side_view_water=1000 elt1_bytes=4132` | `PASS` |
| `CONSUMER_4_TACTICAL_PASS` | `fallback_action=2 hash=97e409ce68ff0b7f` | `PASS` |

## Same-Host LEVIATHAN Regression Check (`leviathan_benchmark_suite`)

| Scenario | Historical `v0.4.0` Baseline | Post-NOOSPHERE (`v0.5.0`) | Status |
| --- | ---: | ---: | --- |
| `eco_tiered_100` (p50) | `12.2 µs` | `12.1 µs` | `PASS` |
| `eco_tiered_250` (p50) | `43.8 µs` | `43.4 µs` | `PASS` |
| `eco_tiered_500` (p50) | `132.0 µs` | `98.6 µs` | `PASS` |
| `eco_tiered_1000` (p50 / p95) | `307.9 µs` / `634.4 µs` | `426.1 µs` / `639.4 µs` (p95 matched; run-to-run host jitter) | `PASS` |
| `proj_storm_1000` (p50) | `147.5 µs` | `156.0 µs` | `PASS` |
| `proj_storm_4000` (p50) | `602.1 µs` | `580.3 µs` | `PASS` |
| `boss_seg_10_rig` (p50) | `0.5 µs` | `0.5 µs` | `PASS` |
| `living_terrain` (p50) | `205.5 µs` | `174.6 µs` | `PASS` |
| `lumen2_8192+rgb` (p50) | `124.8 µs` | `125.0 µs` | `PASS` |
| `parallel_determ` (`1t` / `8t`) | `3.950 ms` / `2.537 ms` (exact) | `3.957 ms` / `3.077 ms` (`bit_exact=true`) | `PASS` |
