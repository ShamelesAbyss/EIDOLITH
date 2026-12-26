# AGENTS.md — EIDOLITH Handoff Guide

- **Active release target**: `v0.5.0 — NOOSPHERE` (branch `feat/v0.5.0-noosphere`, built on `v0.4.0` `df648a1e` + PR #10 `a2b6b67d`).
- **Canonical ledger**: [docs/noosphere/NOOSPHERE-ACCEPTANCE-LEDGER.md](docs/noosphere/NOOSPHERE-ACCEPTANCE-LEDGER.md)
- **Capability matrix**: [docs/noosphere/NOOSPHERE-CAPABILITY-MATRIX.md](docs/noosphere/NOOSPHERE-CAPABILITY-MATRIX.md)
- **Benchmarks**: [docs/noosphere/NOOSPHERE-BENCHMARKS.md](docs/noosphere/NOOSPHERE-BENCHMARKS.md)

## Hard Invariants
- `engine/eidolith` MUST remain `#![forbid(unsafe_code)]`, zero external crates, Rust 2021 edition, MSRV `1.70+`, deterministic.
- Never alter existing `v0.4.0` C ABI layouts or break PR #10 public APIs (`noosphere_neural`, `noosphere_learning`, `agent_budget`, `noosphere_checkpoint`, `noosphere_telemetry`, `hereditas` v1, `cataclysm::frontier::resident`).
- Never fabricate physical Pixel 10 Pro Fold FPS, commit secrets/keystores, or mutate consumer repos' protected branches.

## Verification Commands
```sh
cargo test --manifest-path engine/eidolith/Cargo.toml --release
cargo test --manifest-path engine/eidolith/Cargo.toml --release --features vesperwake-adapter
cargo test --manifest-path engine/eidolith-ffi/Cargo.toml --release
cargo run --manifest-path engine/eidolith/Cargo.toml --release --example noosphere_grand_trials
cargo run --manifest-path engine/eidolith/Cargo.toml --release --example leviathan_benchmark_suite
```
