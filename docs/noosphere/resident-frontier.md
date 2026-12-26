# NOOSPHERE: resident-frontier simulation primitive

Verified source base: `df648a1e032a4903f7773ceb5f142f5d1baca695` (EIDOLITH main and the v0.4.0 tag). This opt-in Rust primitive supplies an epoch barrier around the existing CATACLYSM blight field; it does not change the field's propagation rules or silently use HORIZON's camera-driven terrain residency as the simulated world.

- A host explicitly admits at most the existing 128-chunk engine cap. Each field has one resident owner. Separate saved/unloaded fields stay dormant, then rejoin frozen at the current committed epoch. Missing resident ground rejects setup; inactive neighbors are closed.
- Begin captures in-world resident ground and copies the history/wind once. Each advance call budgets the number of chunks to prepare. Cross-seam reads resolve only against the prior resident fields with matching world, variant and epoch. Even while the budget slices run, the public reader sees the prior epoch. Cancel drops scratch and the final slice swaps the whole prepared epoch.
- Work and scratch are bound by residency rather than the 131,072 × 4,096 logical Titanic dimensions. Begin captures the whole active terrain set synchronously; this cost is not covered by the later prepare budget. BTreeMap lookups keep the first implementation straightforward, not a measured real-time solution. A host can next schedule setup off the UI thread or budget setup against a separately pinned terrain snapshot; this checkpoint does not assume either.
- Real tests use a -1/0 seam with existing stochastic blight, an extreme Titanic coordinate at (65535, 4095), both admission orders, multiple budget sizes, first-epoch no-chain propagation, freeze/reopen, incomplete ground, cancellation and max sparse residents. Existing BLGT payload stays untouched. This does not wire game progression, FFI, Android, saving, physics, HORIZON paging or an automatic off-camera scheduler.

Reproduce using the Rust 1.100.1 toolchain:

```sh
CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 cargo test --offline \
  --manifest-path engine/eidolith/Cargo.toml --lib cataclysm::frontier
```
