# WORLDFORGE v1: multiple continuous worlds

WorldForge is an additive Rust engine API. A host creates an isolated session
per open world, using a durable 128-bit slot ID, a signed seed, and one of the
seven GENESIS sizes. Slots may deliberately share the same seed and size
without sharing edits. A random seed is sampled once from host entropy.
Coordinates are signed horizontally and grow down vertically.

## What we took from No Man’s Sky

- [Murray: Building Worlds Using Math(s)](https://gdcvault.com/play/1024514/Building-Worlds-Using):
  combine fields at different scales. GENESIS supplies large-scale terrain,
  coastlines and depth; WorldForge adds regional mineral propensity and then
  narrower deposits. All fields are evaluated in world coordinates.
- [McKendrick: Continuous World Generation](https://www.gdcvault.com/play/1024265/Continuous_World_Generation_in__No_Man_s_Sky_):
  separate terrain generation, visual representation, and population. This
  engine streams tile chunks rather than constructing spherical voxel meshes.
  Renderers should consume snapshots; device-specific visual detail must not
  change collision or the generated material at a coordinate.
- [Duncan: How I Learned to Love Procedural Art](https://www.gdcvault.com/play/1021805/Art-Direction-Bootcamp-How-I):
  constrain the combinations with art direction. Root Amber, Prism Quartz,
  and Basalt Iron are distinct geological descriptors. The game defines their
  silhouettes, effects, recipes, and use. GENESIS also has separate ecology
  policies for habitat-specific plants and creature behavior. No art,
  source code, or proprietary data from Hello Games is used.

## Vesperwake adoption contract

1. Keep the unchanged VSPR decoder and the existing generation path for legacy
   worlds. Do not regenerate them or infer a new generator from the game version.
2. When Vesperwake chooses to adopt WorldForge, record generator kind/version,
   durable world ID, size and seed in its catalog when creating an opted-in
   slot. An EWFG snapshot must match all those fields on reopen; never fall
   back to blank terrain on a version or identity mismatch.
3. Adapt coordinates and use a new host-owned material table. Do not cast
   GENESIS Matter or Deposit discriminants into Vesperwake tile IDs. Collision,
   mining, rendering, and save should all read the same authoritative session.
   Water and lava need explicit game behavior, not a conversion to stone.
   `write_viewport` provides a bounded, row-major byte plane once all chunks
   are loaded. The host supplies palette and visibility rules; incomplete
   views leave the output untouched.
4. Persist the game state and engine snapshot in one host-owned atomic
   transaction. An EWFG snapshot is a bounded, validated body, not an atomic
   file writer or an authenticated container. Preserve the previous valid slot
   on any failed write. Never repurpose VSPR files for this.
5. Deposits are read-only placement descriptors, not reward authority. Before
   awarding resources, persist depletion, and commit the tile change and
   inventory transaction together; replacing stone must not respawn rewards.

Each advance limits the number of synchronous chunk builds. It is not an
asynchronous scheduler, GPU integration, fluid simulation, or phone frame-rate
claim. The current save uses bounded deltas in memory. Larger worlds will
need disk-backed region storage and background jobs before lifting that cap.

Run a headless coast-to-coast survey (both signed seed arguments are optional):

```sh
cargo run --manifest-path engine/eidolith/Cargo.toml --locked --offline --release \
  --example worldforge_survey -- 82 -17
```

The survey counts generated water and deposits, retains at most three chunks
at once, and edits and reopens a slot for each seed. It does not run a renderer.

## Continental profile (opt-in)

`Profile::Continental` selects generator 2, not an upgrade of an existing
world. The same seed can generate either profile; the save envelope pins the
one selected at creation. Generation 1 (Classic) reopens exactly as before.
The two profiles reject each other's save bodies. The generic C header
`eidolith_worldforge_v1.h` keeps generator selection separate from ABI version.

Continental blends continental uplift, regional ridges, local slopes and
maritime climate. It includes two oceans, natural caves, separate deep
biomes, and an Infernum magma sea above bedrock. A population query can use
the chosen profile for candidate habitat and terrain support. The game still
owns actor instantiation, behavior updates, persistent discoveries and loot.

The scheduler can prepare profile-specific immutable chunks off the owner
thread. Its receipts fence stale jobs after viewport, profile and world
changes. The owner must supply worker execution and eviction policy. A result
is only admitted to a matching session while it has room, and saved edits
are reapplied immediately before publication. A prepared chunk must never
replace an already-resident chunk.

Unix region storage is a separate primitive for atomically replacing one
bounded, world-bound region payload, not an automatic region pager or a
multi-region save transaction. The current session snapshot is still sparse
and bounded; the host can adopt the region store separately.
[Seed Atlas](worldforge-atlas.md) compares independently streamed sections.
