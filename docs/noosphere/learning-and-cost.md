# Agent reinforcement and cost experiments

The read-only model stays shared. Each actor can opt into a bounded integer policy overlay that adjusts its available action scores. A typed receipt lets the simulation owner settle precisely the executed action with a bounded reward, or close it without learning. This is one local reinforcement mechanism: it does not train shared weights, learn new actions, or imply cognition.

The host fixture reopens an ordered command log. Putting food down then clearing it makes an attempted forage fail, which shifts the next choice. Clearing then supplying food reverses the outcome for the otherwise identical actor. In the learning-off control neither order changes the next choice. This exercises committed simulated inventory state, not a scripted reward fed directly to the model; the fixture is not DEMIURGE gameplay.

## Reproducible cost fixture

Run `cargo run --locked --offline --release --manifest-path engine/eidolith/Cargo.toml --example noosphere_budget_bench` from the repository root. The benchmark reports scheduling and recurrent inference separately. It does not time training or simulate terrain, rendering, or device presentation. Across 8,192 ticks, each roster performs exactly 599,040 scheduled decisions with fixed tier capacities and cadence. The 100,000-member roster visits 59,216 distinct members in that interval.

Four measured runs on a shared single-threaded AMD EPYC 9V74 host produced identical work and state digests but materially different timing tails, including when pinned. Do not extrapolate a phone frame-time or a full-world update rate. The generated CSV reports batch percentiles with timing excluded from the replay checksums.
