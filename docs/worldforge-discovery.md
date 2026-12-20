# WorldForge III: The Discovery Gap

Pure-Rust discovery, support, reachability, and blind-walk oracle plus an opt-in
versioned candidate placement policy (`POPULATION_VERSION_V2 = 2`).

Stacked on `feat/worldforge-living-landscapes` (PR #2 @ `f45ca11`). Leaves
`POPULATION_VERSION = 1` (`query_with_profile`), Classic/Continental terrain,
EWFG snapshots, and the C ABI untouched. No Vesperwake files are modified.

## What Is Measured (Four Separate Layers)

| Layer | Meaning | Authority |
| --- | --- | --- |
| **Generated** | Candidate exists with a stable `CandidateId`, type, and world location | WorldForge |
| **Supported** | Live tile view satisfies footprint, clearance (2-tile headroom for grounded), and liquid/solid rules | WorldForge |
| **Reachable** | Versioned `TraversalProfile` has a route witness replayed step-by-step by `verify_witness` | WorldForge |
| **Worthwhile** | Physical opportunity vs host-confirmed `InteractionPolicy` (`ReferencePolicy` is clearly labeled engine-only) | Game host |

Outcome taxonomy: `reached`, `no_candidate`, `no_supported_candidate`,
`unreachable_within_model`, `missing_prerequisite`, `budget_exhausted`,
`missing_input`, `stale_snapshot`. Unknown (`budget_exhausted`) results always
remain in the denominator and are separated from un-sampled strata
(`oracle_not_sampled`).

## Versioned Traversal Profiles (`TRAVERSAL_PROFILE_VERSION = 1`)

- **`new_traveler`**: walk/jump/safe drop (`jump_height=3`, `jump_reach=3`, `safe_fall=6`, shallow wade `max_swim_depth=2`); no excavation, no placement.
- **`basic_excavator`**: `tool_tier=1`, up to 10 soft-material excavations (soil/sand/ice); no stone, no placement.
- **`prepared_traveler`**: `tool_tier=2`, up to 20 excavations (including stone/reef/aetherstone/obsidian) and 8 block placements with stock tracking.

`verify_witness` independently replays every step on a `DisposableWorld` overlay
and rejects diagonal corner cutting, wall footing, missing headroom, unsafe
falls, mining protected/bedrock terrain, placing without stock, underwater depth
exceeding limits, and stale `SnapshotStamp` revisions.

Blind walks (`LeftFirst`, `RightFirst`, `CueFollowing`) observe only exposed
candidates within integer Bresenham line-of-sight (`has_line_of_sight`). Solid
blocks stop sight: concealed ore and buried landmarks never guide exploration.

## Paired Evaluation: V1 Legacy vs V2 Reachable

`PlacementPolicy::V2Reachable` (`query_with_policy`) keeps terrain, chunk/region
size, `CANDIDATES_PER_REGION = 4`, landmark rarity (`choice % 3 == 0`), and
west-vs-east visit-order independence intact. It runs up to 6 deterministic
column probes per quadrant, preferring grounded candidates with 2-tile headroom,
walkable horizontal frontage, and dry-bank footing. `CandidateId.population_version`
is set to `2` so V1 and V2 IDs never collide.

| Corpus | Policy | n | Supported / Gen | Landmarks | Walk p50 / p90 / p95 | Walk Worst | Unresolved | Oracle Reached / Sampled (Budget Exhausted) | Oracle p50 / p90 / Worst |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Tuning (`10_000..10_064`, Tiny) | V1 Legacy | 64 | 6,634 / 6,804 (97.5%) | 298 | 150 / 240 / 320 | 910 | 0 | 59 / 64 (5) | 114 / 170 / 272 |
| Tuning (`10_000..10_064`, Tiny) | **V2 Reachable** | 64 | **7,303 / 7,303 (100.0%)** | **298** | **130 / 190 / 210** | **250** | 0 | **63 / 64 (1)** | **110 / 138 / 176** |
| Locked Eval (`90_000..90_064`, Tiny) | V1 Legacy | 64 | 6,680 / 6,847 (97.6%) | 282 | 150 / 240 / 250 | 420 | 0 | 61 / 64 (3) | 120 / 182 / 324 |
| Locked Eval (`90_000..90_064`, Tiny) | **V2 Reachable** | 64 | **7,347 / 7,347 (100.0%)** | **282** | **140 / 230 / 240** | **260** | 0 | 61 / 64 (3) | **110 / 176 / 208** |
| Regression (`-256..=255` × 7 sizes) | V1 Legacy | 3,584 | 291,800 / 301,458 (96.8%) | 11,605 | 140 / 240 / 342 | 1,086 | 2 | 212 / 224 (12; 3,360 not sampled) | 110 / 170 / 384 |
| Regression (`-256..=255` × 7 sizes) | **V2 Reachable** | 3,584 | **343,630 / 343,630 (100.0%)** | **11,605** | **120 / 200 / 230** | **484** | **0** | **220 / 224 (4; 3,360 not sampled)** | **100 / 154 / 200** |

### Paired World-by-World Changes (Honest Trade-Offs)

- **Tuning (`n=64`)**: 25 improved, 32 unchanged, 7 regressed (worst regression: seed `10037`, Tiny, `130 → 200`).
- **Locked Eval (`n=64`, held-out)**: 24 improved, 30 unchanged, 10 regressed (worst regression: seed `90059`, Tiny, `120 → 190`).
- **Regression (`n=3,584`)**: 1,208 improved, 1,896 unchanged, 480 regressed (worst regression: seed `-251`, Medium, `0 → 360`).

Regressions occur when a V1 random probe happened to land right beside spawn
while V2 picks a better-supported, flatter-frontage grounded ledge elsewhere in
the quadrant. Rare landmark counts stayed **exact** across all three corpora
(`298`, `282`, `11,605`).

### Worst 5 Baseline Tuning Worlds (V1 → V2)

| Seed | Province | V1 Left / Right / Cue | V1 Oracle | V2 Left / Right / Cue | V2 Oracle |
| ---: | --- | --- | --- | --- | --- |
| `10022` | Highlands | `910` / `None` / `None` | `budget_exhausted` | `0` / `0` / `0` (ridge candidate at `(-4, 133)`) | `reached` |
| `10030` | Highlands | `None` / `910` / `910` | `budget_exhausted` | `230` / `210` / `210` | `168 (reached)` |
| `10015` | Forest | `None` / `650` / `650` | `budget_exhausted` | `230` / `110` | `reached` |
| `10010` | Highlands | `332` / `772` / `772` | `272 (reached)` | `230` / `150` | `reached` |
| `10016` | Forest | `330` / `320` / `320` | `budget_exhausted` | `250` / `140` | `reached` |

## Reproduce

```sh
# Regression & oracle unit tests
cargo test --manifest-path engine/eidolith/Cargo.toml --locked --offline --release --test worldforge_discovery

# Paired V1 vs V2 survey across tuning, locked eval, and 3,584 regression configs
cargo run --manifest-path engine/eidolith/Cargo.toml --locked --offline --release \
  --example worldforge_discovery_survey -- --corpus all --policy compare

# Visual discovery atlas (matched plain + route-overlay PPMs, odd 193x97 dimensions)
cargo run --manifest-path engine/eidolith/Cargo.toml --locked --offline --release \
  --example worldforge_discovery_atlas -- /tmp/wf_discovery_atlas

# Host adoption reference client
cargo run --manifest-path engine/eidolith/Cargo.toml --locked --offline --release \
  --example worldforge_discovery_client -- 10022
```

## v0.0.4 Adoption Contract

1. Pin `PlacementPolicy::V1Legacy` (or continue calling `query_with_profile`) for existing worlds so `CandidateId` and placements stay 100% bit-identical.
2. Opt new worlds into `PlacementPolicy::V2Reachable` via `query_with_policy` and record `population_version = 2` in the host catalog.
3. Implement `InteractionPolicy` in the game repo to confirm gameplay eligibility, recipes, rewards, and quests; treat `ReferencePolicy` as benchmark-only.
4. Before publishing an async route or acting on a witness, call `verify_witness` with the current `SnapshotStamp` to reject stale results.
5. Keep terrain edits, entity spawns, depletion, and save transactions game-owned; `discovery.rs` never mutates world state.
6. Evidence scope: all figures above are host-side Rust/CPU simulation results (`x86_64-unknown-linux-gnu` release). They do **not** establish Android presentation, software Vulkan compute parity (glslc unavailable in this WSL environment), emulator gameplay, or physical Fold frame rates.
