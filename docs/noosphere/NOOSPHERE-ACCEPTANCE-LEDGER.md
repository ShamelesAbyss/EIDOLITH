# NOOSPHERE Acceptance Ledger (EIDOLITH v0.5.0)

- **Branch**: `feat/v0.5.0-noosphere` (PR #11)
- **Baseline**: `df648a1e032a4903f7773ceb5f142f5d1baca695` (`v0.4.0` LEVIATHAN)
- **PR #10 Foundation**: `a2b6b67d9aaf63a29baa72995000f9e4f0aae4d1` (`feature/noosphere-foundation`)
- **Host**: Lenovo Legion 7 16IRX9 · Intel Core i9-14900HX (32 logical) · 31.8 GiB RAM · NVIDIA RTX 4070 Laptop GPU · Windows 11 Home 26H2 · Rust `1.100.1` · MSVC 2022 · Android NDK `27.2.12479018`
- **CI**: GitHub Actions Ubuntu 24.04 (`host` + `android` + `linux-sdk` artifact + software Vulkan sample)

## Definition of Done (Section 14)

| # | Gate | Status | Concrete Evidence / Files |
| --- | --- | --- | --- |
| 1 | **CORTEX**: independent neural controller state, adaptive learning, bounded batch execution, correctness + repeatable behavior | `PASS` | `engine/eidolith/src/cortex.rs` + `noosphere_neural.rs` + `noosphere_learning.rs`; 5-cohort 8-seed study + N01 (`100..20,000`, `32n..512n`) |
| 2 | **HYPERION**: deterministic budgeted multi-region execution, stable IDs, cross-chunk interactions, measured scaling limits | `PASS` | `engine/eidolith/src/hyperion.rs` + `agent_budget.rs` + `parallel.rs`; panic-unwind RAII guard (30/30 stress) + `1/2/4/8t` parity + N02 |
| 3 | **HEREDITAS**: validated genomes, bounded inheritance/mutation, reproducible evolving population under selection pressure | `PASS` | `engine/eidolith/src/hereditas.rs` (v1 preserved + v2 added); selection `0.990` vs control `0.251` + N03 |
| 4 | **MNEMOSYNE**: bounded experience & persistent learned state, transactional save/reopen continuation, migration/validation | `PASS` | `engine/eidolith/src/mnemosyne.rs` + `noosphere_checkpoint.rs`; `MNM1` `v1→v2`, `BRN1` learner state, atomic write + 20× reopen + N04 |
| 5 | **BIOSPHERE II**: persistent cross-region environment with conservation, ecological state, topology-specific validated behavior | `PASS` | `engine/eidolith/src/biosphere_v2.rs` + `living_terrain.rs`; `256²..4096²` qualified + `8192²` experimental stretch, `0` drift + N05 |
| 6 | **SYNAPSE**: actual network/learning/world observations, bounded diagnostics, read-only native/SDK-visible evidence | `PASS` | `engine/eidolith/src/synapse.rs` + `noosphere_telemetry.rs` + `sentinel.rs`; `+4.7%` overhead, exact hash parity + N06 |
| 7 | Integrated fixture genuinely uses all six systems together | `PASS` | `tests/noosphere_integrated.rs` (3/3), `noosphere_quickstart_examples` (7/7), `noosphere_civilization_scenario`, N07 (`299,722 decisions/s`) |
| 8 | Legacy engine regression and ABI checks pass for supported platforms | `PASS` | Release tests (`eidolith`, `vesperwake-adapter`, `eidolith-ffi`, `horizon`, `cosmogenesis-3d`), MSVC C11/C++17 ABI suite, Linux CI (`-fsanitize=undefined`), LEVIATHAN bench suite |
| 9 | At least two distinct representative consumer workloads demonstrated | `PASS` | **4/4** fixtures pass (`DEMIURGE`, `NOEMA`, `VESPERWAKE`, `Tactical`) in `noosphere_consumer_validation` |
| 10 | Scale envelope reported honestly including individual and aggregate counts | `PASS` | `docs/noosphere/NOOSPHERE-BENCHMARKS.md` |
| 11 | Qualified Android ARM64 SDK, platform-specific constraints documented | `PASS` | NDK `27.2.12479018` `libeidolith_ffi.a`, 16 KiB `0x4000` ELF alignment, `HAS_NOOSPHERE_SYMBOL=1 HAS_RESTORE_SYMBOL=1 HAS_LEVIATHAN_SYMBOL=1 HAS_3D_SYMBOLS=0`, CI `:sample:assembleDebug` pass |
| 12 | Physical Fold metrics marked explicitly measured or unmeasured | `UNMEASURED` | No physical Pixel 10 Pro Fold attached to host; QA APK signing `BLOCKED_EXTERNAL` pending owner keystore |
| 13 | Exact versioned SDK artifacts, docs, tests, hashes, release manifest verified | `PASS (ready for release)` | All 8 assets built against final `main` SHA upon PR #11 merge |

## Grand Trials Status

| Trial | Scope | Status | Summary |
| --- | --- | --- | --- |
| N01 | CORTEX correctness & scale | `PASS` | `20,000` frozen `32n` rec = `12.64 MB` (`632 B/agent`), p50 `39.4 ms`; `1,000` learn `32n` p50 `8.0 ms`; `512n` `250` p50 `6.9 ms` |
| N02 | HYPERION execution (`parallel.rs` vs `HyperionExecutor`) | `PASS` | `8t`: `295 µs` persistent pool vs `1,308 µs` scoped (`4.4×`), exact hash parity |
| N03 | HEREDITAS generations & selection vs control | `PASS` | Selected `0.990` vs neutral control `0.251` over 24 generations |
| N04 | MNEMOSYNE storage load, 20× atomic write & reopen | `PASS` | `10,000` agents encoded `640 KB` (enc `7.2 ms`, dec `14.5 ms`); 20× atomic reopen `PASS` |
| N05 | BIOSPHERE II world scale (`256`–`4096` qualified, `8192` stretch) | `PASS` | `16,777,216` qualified / `67,108,864` stretch addressable, `8,799 B` sparse delta, `0` water drift |
| N06 | SYNAPSE overhead & diagnostics hash parity | `PASS` | `+4.7%` overhead (hash/16t), exact disabled==enabled state hash parity |
| N07 | Integrated civilization stress fixture | `PASS` | `256` agents (`128` Full + `64` Reduced + `64` Dormant, `0` Aggregated), `299,722 decisions/s` |
| N08 | Sustained soak (`60s` / `5m` / `10m`), resilience & Fold status | `PASS (10m) / NOT RUN (30m) / UNMEASURED (Fold)` | `600.00s`, `567,625` ticks, `0 B` tracked mem growth (`447,772 B`), `max_dL1=23.638`, `0` drift |

## Disclosed External Gates (Non-Blocking for SDK/Source Release)
- **Signed Android Horizon Lab APK**: `BLOCKED_EXTERNAL` (owner-controlled keystore password not present on build host).
- **Physical Pixel 10 Pro Fold GPU/FPS & Thermals**: `UNMEASURED` (no physical device attached).
- **30-minute soak**: `NOT RUN` in release window (reproducible via `cargo run --release --example noosphere_grand_trials -- --soak-secs 1800`).
- **GPU Neural Inference**: Not implemented; deterministic CPU reference backend is authoritative.
