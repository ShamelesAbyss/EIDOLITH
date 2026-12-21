<p align="center"><img src="docs/brand/zenith.svg" width="100%" alt="EIDOLITH — From mathematics, worlds emerge."></p>

<p align="center">
  <b>Independent procedural game engine by Shameless Abyss</b><br>
  Rust · C11 / C++17 · Vulkan · Android ARM64<br><br>
  <a href="#downloads">Downloads</a> · <a href="#getting-started">Quick start</a> · <a href="#visual-gallery">Gallery</a> · <a href="#architecture">Architecture</a> · <a href="#performance--evidence">Evidence</a> · <a href="https://github.com/ShamelesAbyss/EIDOLITH/actions">CI</a> · <a href="LICENSE">Apache 2.0</a>
</p>

**Carve a staircase across a region boundary. Travel 18,000 tiles away. Close the world.** When you return, every step should be where you left it. Open a second world with the same seed and the rock should still be solid.

EIDOLITH generates the landscape from a seed and stores your changes under a separate world ID. Its largest Continental map spans **131,072 × 4,096 tiles**. The Horizon runtime streams nearby chunks and keeps a limited number of edit pages in memory.

<p align="center"><img src="docs/brand/eclipse.jpg" width="100%" alt="Eclipse, EIDOLITH brand artwork of a crystal suspended over a lake between two auroras"><br><sub>ECLIPSE &nbsp; / &nbsp; Brand artwork · <a href="#visual-gallery">See the engine output ↓</a></sub></p>

## Downloads

**[v0.1.0 · The Long Horizon](https://github.com/ShamelesAbyss/EIDOLITH/releases/tag/v0.1.0-long-horizon)** is the first public engine release. Start with Horizon Lab to explore a world or download the SDK to build a host application.

| Start here | Package |
| --- | --- |
| Explore on Android 8+ | [Horizon Lab APK · ARM64](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-Horizon-Lab-v0.1.0-arm64.apk) |
| Build a native host | [Windows x64](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-SDK-v0.1.0-Windows-x86_64.zip) · [Linux x64](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-SDK-v0.1.0-Linux-x86_64.tar.gz) · [Android ARM64](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-SDK-v0.1.0-Android-arm64.zip) |
| Inspect Vulkan output | [Observatory · Windows x64](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-Observatory-v0.1.0.zip) |
| Audit the release | [Source](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-Engine-v0.1.0-Source.zip) · [Docs](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-Documentation-v0.1.0.zip) · [Benchmarks](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-Benchmark-Results-v0.1.0.zip) · [SHA256SUMS](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/SHA256SUMS) |

> **Fold users** · The [rotation and drag fix](https://github.com/ShamelesAbyss/EIDOLITH/pull/5) landed on `main` in [Horizon Lab 0.2.2, version code 4](android/horizon-lab/build.gradle.kts). Check the app version separately from the engine release tag. See [device observations](#physical-fold-observations) for test coverage.

## Getting started

### Generate two worlds

From the repository root, use Rust and Cargo to render a pair of cross-sections. Open `seeds.svg` in a browser, then change either seed to compare coastlines, caves and deposits. The core has no external crate dependencies.

```sh
cd engine/eidolith
cargo run --offline --locked --release --example worldforge_atlas -- seeds.svg 82 -17
cd ../..
```

[Atlas options](docs/worldforge-atlas.md) · [SDK quick start for C11 and C++17](docs/sdk-quickstart.md) · [Android host guide](android/README.md)

<details>
<summary><b>Run the tests and reproduce the million-edit check</b></summary>

Run these commands from the repository root in a POSIX shell. The two verifier invocations share a fresh temporary store. The second process reads the committed edits from disk.

```sh
cargo test --manifest-path engine/eidolith/Cargo.toml --locked --offline --release
cargo test --manifest-path engine/eidolith-horizon/Cargo.toml --release
cargo test --manifest-path engine/eidolith-ffi/Cargo.toml --release --features horizon-v2

store=$(mktemp -d)
cargo run --manifest-path engine/eidolith-horizon/Cargo.toml --release --example million_edit_verify -- write "$store" 1048576
cargo run --manifest-path engine/eidolith-horizon/Cargo.toml --release --example million_edit_verify -- verify "$store" 1048576
```

Look for `verified=1048576`, `mismatches=0` and `neighbor_mismatches=0`. The store remains in `$store` for inspection.

</details>

<img src="docs/brand/rift.svg" width="100%" alt="">

## Visual gallery

### One seed, two histories

The [Vulkan Observatory](native/observatory) rendered these six frames on an RTX 4070 Laptop GPU. Follow the staircase across the gold region boundary.

<img src="docs/assets/horizon-contact-sheet.png" width="100%" alt="Six Vulkan captures showing a coast, a region boundary before and after excavation, residency, a reopened staircase and a pristine twin.">

**Top row** · The camera moves from the coast to the seam at `x = −1 → 0`. A trench, a staircase and a sand marker cross the boundary.

**Bottom row** · The overlay highlights edited regions in amber. After the 18,000-tile journey and a cold reopen, the middle frame matches the edited view byte for byte. The last frame uses a different world ID with the same seed.

### Below the coastline

<img src="docs/assets/worldforge-sections.svg" width="100%" alt="Two sampled Continental cross-sections showing the surface, cave networks and deep strata.">

The [WorldForge atlas](docs/worldforge-atlas.md) samples one tile per pixel. Read each strip from coast to coast. Fine veins and narrow tunnels can fall between samples.

<details>
<summary><b>Can an explorer reach the landmarks?</b></summary>

<img src="docs/assets/discovery-multi-seed.png" width="100%" alt="Paired legacy and reachable placement maps for seeds 10022, 10030 and 10015.">

The left column uses legacy placement. The right uses the opt-in `V2Reachable` policy. A plus marks spawn and magenta marks the target. Across 3,584 worlds, the median blind walk fell from **140 to 120 steps**. The separate route oracle reached 220 of 224 sampled targets under V2 and exhausted its search budget on four.

[Read the paired evaluation](docs/worldforge-discovery.md)

</details>

<img src="docs/brand/rift.svg" width="100%" alt="">

## Architecture

| Layer | What it owns |
| --- | --- |
| [WorldForge](docs/worldforge.md) | Generates climate, coastlines, geology and habitats from a seed. [Living Landscapes](docs/worldforge-living-landscapes.md) packages material, moisture, light and geology for rendering. |
| [Horizon](docs/worldforge-long-horizon.md) | Streams 32 × 32 chunks, pages edits by 256 × 256 region and commits changes across regions through a single active root. |
| [Rust core](engine/eidolith/src/lib.rs) | Runs fixed-step simulation, visibility, render caching, audio primitives and telemetry. The core forbids unsafe Rust. |
| [Native interface](engine/eidolith-ffi) | Exposes a C ABI for native hosts. Enable `horizon-v2` for streaming and storage. The legacy world session retains its 262,144-edit limit. |
| [Horizon Lab](android/horizon-lab) | Handles touch, surface lifecycle, stress presets and report export. Android shades tiles on the CPU and presents them through Vulkan. |
| [Observatory](native/observatory) | Runs desktop Vulkan compute shaders and reads pixels back for comparison. It runs headlessly. |

## Performance & evidence

In the [WorldForge IV host run](docs/worldforge-iv-evidence.md), a fresh process checked **1,048,576 edits across 64 regions** and **1,024 untouched neighbors**. Every cell matched.

| Desktop measurement | Result |
| --- | ---: |
| Cached edit pages | 8 |
| Peak memory tracked by the engine | 5.00 MiB |
| Store on disk | 3.01 MiB |
| Files opened at startup | 3 |
| Write / fresh verification | 1.70 s / 1.19 s |

The memory figure covers the engine’s own accounting. Total process memory includes additional allocations. On the i9-14900HX, the four-worker crossing trace took **4.11 ms at p95** and the vertical shaft took **12.53 ms at p95**. These traces measure streaming work. Full frames also include simulation and rendering.

### Physical Fold observations

An earlier Horizon Lab 0.2.0 run on a Pixel 10 Pro Fold with GrapheneOS completed the three-minute endurance preset using direct Vulkan. The device reported 1,048,631 durable edits and **9,456 swapchain recreations in 9,456 presentations**.

The presenter now handles the surface transform and [tests all four cardinal rotations](tests/horizon_rotation.cpp). Physical confirmation of the corrected build, sustained 120 FPS and independent Android verification of a million edits after reopening remain outstanding.

[Evidence register](docs/worldforge-iv-evidence.md) · [Storage and recovery](docs/worldforge-long-horizon.md) · [Verification scope](docs/verification.md) · [Changelog](CHANGELOG.md)

<img src="docs/brand/rift.svg" width="100%" alt="">

## WorldForge development

Follow [VI · Cosmogenesis](https://github.com/ShamelesAbyss/EIDOLITH/pull/6) for world planning, the generation pipeline and the 3D proof, and [VII · Overdrive](https://github.com/ShamelesAbyss/EIDOLITH/pull/7) for lighting, ecology and streaming cache work. These links track development separately from the v0.1.0 packages.

## Vesperwake

EIDOLITH began in [Vesperwake at 7c798f1](https://github.com/ShamelesAbyss/Vesperwake/commit/7c798f131700371002f8e45970d7b1af45032b74). New games can supply their own world rules, render snapshots and audio events. The optional `vesperwake-adapter` isolates the original game’s save format and rules. Its art, cinematics, saves and signing credentials stay with the game.

[Origin and compatibility](docs/origin.md) · [Vesperwake](https://github.com/ShamelesAbyss/Vesperwake) · [EIDOLITH Diagnostics](https://github.com/ShamelesAbyss/EIDOLITH-Diagnostics) · [Brand artwork](docs/brand)

<img src="docs/brand/nadir.svg" width="100%" alt="Shameless Abyss">

<p align="center"><i>In loving memory of <a href="https://github.com/ShamelesAbyss/Ashlan-Eternal-Memory">Ashlan Haley Rapponotti</a></i><br>June 21, 2003 · November 13, 2026</p>
