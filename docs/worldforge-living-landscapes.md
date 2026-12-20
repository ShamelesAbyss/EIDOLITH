# WorldForge: Living Landscapes

This standalone EIDOLITH experiment builds a deterministic path from seeded
terrain to rendered material color. It stacks on the opt-in Continental generator.
It changes neither the Classic nor Continental terrain rules, chunk identity,
existing snapshots, or C ABI; it is not a Vesperwake integration.

| Layer | Responsibility |
| --- | --- |
| Rust WorldForge | Canonical terrain, committed edits, seeded climate and geology; bounded viewport snapshot |
| C++ reference | Validates the plane and computes reference RGBA8 colors |
| Vulkan compute | Shades the same plane; the host verifies every RGBA byte before exporting an image |

## Snapshot v1

The output is a tightly packed, row-major array; increasing WorldForge Y
moves down. Each four-byte cell is `[material, moisture, ambient, geology]`,
with channels in the range 0 through 255. The material IDs are stable for
this format: 0 sky air, 1 water, 2 lava, 3 soil, 4 stone, 5 ice, 6 reef,
7 sand, 8 aetherstone, 9 obsidian, 10 bedrock, 11 below-surface air.
The maximum extent is 256 by 256 (256 KiB of source cells); dimensions and
the format version are supplied out of band. The Rust result also identifies the
world, generator and viewport outside the plane. There are no hidden deposit IDs
or save records in the plane. Raw cave geometry is for local previews or a
visibility-filtered renderer, not an unfiltered player/network payload.

The Rust caller must first make the viewport resident and gets an error
without any writes if it is not. Overlap is invariant to the viewport's
origin and editing changes the next snapshot without adding a terrain authority.
An asynchronous host must discard results from stale session/request epochs and
publish only after success; reopening the same world key is not a fresh epoch.

For authoring, `TerrainProfile::character` exposes ridge and basin shape,
grade, roughness and local descent from unedited terrain. It does not simulate
water. The ecology survey reports candidate and habitat diversity rather than
pretending that candidates are live creatures. On the four sampled Tiny seeds
(-17, 82, 83, 123456), Continental saw 25–28 distinct candidate species and
20–29 empty survey regions; Classic saw 35–39 and 8. Continental gives stronger
between-seed variation in this sample but needs better local habitat coverage.

## Reproduce

```sh
bash tools/check-worldforge-material.sh /tmp/eidolith-landscapes
```

Requires Rust, a C++17 compiler, Vulkan 1.1 headers/loader, `glslc`, and Mesa
lavapipe. The host runner is a one-shot readback fixture, not the mobile
render loop. Its output does not qualify Android presentation, sustained
FPS, terrain chunk streaming performance, or visual parity with other games.
