<p align="center"><img src="docs/brand/zenith.svg" width="100%" alt="EIDOLITH — From mathematics, worlds emerge."></p>

<p align="center">
  <b>Independent procedural game engine by Shameless Abyss</b><br>
  Rust · C11 / C++17 · Vulkan · Android ARM64<br><br>
  <a href="#downloads">Downloads</a> · <a href="#capabilities">Capabilities</a> · <a href="#getting-started">Quick start</a> · <a href="#visual-gallery">Gallery</a> · <a href="#architecture">Architecture</a> · <a href="#performance--evidence">Evidence</a> · <a href="https://github.com/ShamelesAbyss/EIDOLITH/actions">CI</a> · <a href="LICENSE">Apache 2.0</a>
</p>

**Carve a staircase across a region boundary. Breach a wet-clay bank beneath a perched lake. Watch the timber span fracture, the light flood in, and the sound echo down the cavern.** Travel thousands of tiles away, close the process, and return — every change is still yours while a same-seed twin remains untouched.

**[EIDOLITH v0.5.0 · NOOSPHERE](docs/release-v0.5.0.md)** extends **[v0.4.0 · LEVIATHAN](docs/release-v0.4.0.md)** with six coordinated, zero-dependency, pure safe-Rust subsystems for evolving worlds and adaptive artificial minds: **CORTEX** (adaptive neural controllers), **HYPERION** (persistent deterministic worker pool & 8-phase multi-region scheduler), **HEREDITAS** (genomes, lineages & neuroevolution), **MNEMOSYNE** (bounded memory & transactional `MNM1`/`ENCP` persistence), **BIOSPHERE II** (sparse `4096×4096` top-down hydrology/fire/ecology + side-view adapter), and **SYNAPSE** (read-only neural & simulation observability), plus the additive [`eidolith_noosphere_v1.h`](engine/eidolith-ffi/include/eidolith_noosphere_v1.h) C11/C++17 SDK. See [Architecture](docs/noosphere/NOOSPHERE-ARCHITECTURE.md) · [Benchmarks](docs/noosphere/NOOSPHERE-BENCHMARKS.md) · [Compatibility](docs/noosphere/NOOSPHERE-COMPATIBILITY-AND-MIGRATION.md) · [Acceptance Ledger](docs/noosphere/NOOSPHERE-ACCEPTANCE-LEDGER.md). Physical Pixel 10 Pro Fold presentation FPS remains **`UNMEASURED`**.

**[EIDOLITH v0.4.0 · LEVIATHAN](docs/release-v0.4.0.md)** adds swept multi-projectile collision, melee and parry resolution, articulated bosses, tiered creature AI and reactive terrain. [Run the C11 host](engine/eidolith-ffi/tests/leviathan_v1.c) or measure a scenario with `cargo run --manifest-path engine/eidolith/Cargo.toml --release --example leviathan_benchmark_suite`. These benchmarks measure host simulation time. Physical Android presentation remains unmeasured.

EIDOLITH **`v0.3.0 | INFINITUM`** builds on **`v0.2.0 | CONVERGENCE`** with **Lumen** atmosphere & material shading, **Resonance** terrain-occluded acoustics & audio bus mixing, **Kinetics 2D** rigid-body swept CCD, **Creator Content Packs**, a **coupled end-to-end expedition**, and **Universalis U1/U2/U3** 3D volumetric meshing, multi-LOD & cube-sphere coordinates — all zero-external-dependency Rust with portable C11/C++17 SDKs.

<p align="center"><img src="docs/brand/eclipse.jpg" width="100%" alt="Eclipse, EIDOLITH brand artwork of a crystal suspended over a lake between two auroras"><br><sub>ECLIPSE &nbsp; / &nbsp; Brand artwork · <a href="#visual-gallery">See real engine output ↓</a></sub></p>

## Downloads

[LEVIATHAN source and SDK releases](https://github.com/ShamelesAbyss/EIDOLITH/releases) · [C API](engine/eidolith-ffi/include/eidolith_leviathan_v1.h) · [Host measurements](docs/release-v0.4.0.md)

### Previous packages

**[v0.3.0 · INFINITUM](https://github.com/ShamelesAbyss/EIDOLITH/releases/tag/v0.3.0)** remains available for hosts using the previous SDK. ([`v0.2.0 · CONVERGENCE`](https://github.com/ShamelesAbyss/EIDOLITH/releases/tag/v0.2.0) remains immutable.)

| Start here | Package |
| --- | --- |
| Build a native host | [Windows x64](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.3.0/EIDOLITH-SDK-v0.3.0-Windows-x86_64.zip) · [Linux x64](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.3.0/EIDOLITH-SDK-v0.3.0-Linux-x86_64.tar.gz) · [Android ARM64](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.3.0/EIDOLITH-SDK-v0.3.0-Android-arm64.zip) |
| Hear the audio engine | [Audio Lab WAVs · 48 kHz Stereo](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.3.0/EIDOLITH-Audio-Lab-v0.3.0.zip) |
| Audit the release | [Source](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.3.0/EIDOLITH-Engine-v0.3.0-Source.zip) · [Docs](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.3.0/EIDOLITH-Documentation-v0.3.0.zip) · [Benchmarks](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.3.0/EIDOLITH-Benchmark-Results-v0.3.0.zip) · [Manifest](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.3.0/RELEASE-MANIFEST-v0.3.0.json) · [SHA256SUMS](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.3.0/SHA256SUMS) |
| Explore on Android 8+ | Latest signed public APK: [Horizon Lab v0.1.0 · ARM64](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-Horizon-Lab-v0.1.0-arm64.apk) *(see note below)* |

> **Horizon Lab signing status** · Horizon Lab `v0.3.0` (`versionCode = 6`, `versionName = "0.3.0-infinitum"`) builds cleanly, passes 16 KiB ZIP/ELF alignment, and carries `0` 3D symbols, but QA keystore signing remains `BLOCKED_EXTERNAL` because the keystore password is not configured on this host.

## Capabilities

| Subsystem | Status | Scope |
| --- | --- | --- |
| **WorldForge I–VII** (Continental, Discovery, Horizon, Cosmogenesis, Overdrive) | **Supported (2D)** | Seamless deep furnace wave, 35 staged passes, 32 `CosmoMatter`, `EHS1` & `EHS2` stores |
| **LUMEN** (`eidolith::lumen_atmosphere`) | **Supported (2D)** | 5-regime continuous biome weights, hysteresis sky blending, 32-material appearance, lit cross-sections |
| **RESONANCE** (`eidolith::resonance_acoustics`) | **Verified (Offline DSP)** | Terrain ray-cast occlusion, cavern reverb, 6-bus `BusMixer`, deduplicator, ambience beds, WAV export + C ABI hook |
| **KINETICS 2D** (`eidolith::kinetic_bodies`) | **Supported (2D)** | Swept CCD anti-tunneling, `BreakableLink`, buoyancy, 4-pass stack, `TriggerTracker`, `EK2D` v1 codec |
| **Creator Content Packs** (`eidolith::content_pack`) | **Supported** | Validated `ContentPackV1` schemas allowing distinct game rulesets on the unchanged core |
| **Coupled Expedition** (`eidolith::infinitum_expedition`) | **Experimental Integrated** | End-to-end real `WorldPlan` site uniting Alchemy, incremental Lighting, Kinetics, AI, Biosphere & Audio |
| **Vulkan Compute** (`cosmo_render.comp.spv`) | **Verified (RTX 4070)** | Discrete GPU compute dispatch & pixel readback |
| **UNIVERSALIS U1/U2/U3** (`eidolith-cosmogenesis-3d`) | **Prototype Only** | 6-face neighbor-culled mesher, multi-LOD, swept 3D CCD, cube-sphere coords; excluded from 2D Android |
| **Physical Fold qualification** | **Unmeasured on v0.3.0** | Requires owner Pixel 10 Pro Fold (GrapheneOS, touch-only) |

## Getting started

```sh
# Generate 3 playable Resonance WAV files (48 kHz stereo PCM)
cargo run --manifest-path engine/eidolith/Cargo.toml --locked --offline --release --example resonance_lab_wav -- ./audio_out

# Run the coupled end-to-end Infinitum expedition (WAV + before/after + lit Lumen PPM)
cargo run --manifest-path engine/eidolith/Cargo.toml --locked --offline --release --example infinitum_expedition_demo -- ./exp_out

# Render the Universalis 3D volumetric triptych (lit / normal / depth)
cargo run --manifest-path engine/eidolith-cosmogenesis-3d/Cargo.toml --locked --offline --release --example universalis_3d_lab -- ./lab3d_out
```

[SDK quick start](docs/sdk-quickstart.md) · [Infinitum acceptance ledger](docs/infinitum-acceptance.md) · [v0.3.0 release notes](docs/release-v0.3.0.md) · [Android host guide](android/README.md)

<img src="docs/brand/rift.svg" width="100%" alt="">

## Visual gallery

### Coupled Infinitum expedition — before & after breach

Discovered on a real generated `WorldPlan` site (`seed=20261220`): untouched wet-clay bank (left) vs breached plug with live flowing channel, shimmering water caustics, incremental lighting parity (`parity=true`), fractured timber span (`fractured=true`), fleeing grazer, and synchronized stereo WAV output (`right`).

<img src="docs/assets/infinitum-expedition-before-after.png" width="100%" alt="Before and after frames of the coupled Infinitum expedition breaching a perched reservoir over a buried hall.">

### Seamless deep furnace — four Cosmogenesis worlds (`v0.3.0`)

The seeded `DOMAIN_THERMAL` wave eliminates the flat horizontal furnace boundary across all four sampled seeds (`-71432969`, `10007`, `10022`, `20261220`).

<img src="docs/assets/cosmogenesis-seed-gallery.png" width="100%" alt="2x2 grid of four Cosmogenesis worlds showing seamless undulating deep furnace boundaries, faults, strata, perched lakes, caves, oceans, and sky islands.">

### Lumen lit cross-section (`eidolith::lumen_atmosphere`)

<img src="docs/assets/infinitum-lumen-lit-world.png" width="100%" alt="Lit cross-section rendered with Lumen continuous atmosphere, material appearance, depth fog, crystal veins, and exposed-ledge highlights.">

### Universalis 3D lab triptych (`PROTOTYPE_ONLY`)

CPU software perspective render of a terraced two-brick volumetric canyon with an excavated cross-brick tunnel (`EU3D` v1 round-tripped): **Lit Shaded** (left), **World-Space Normals** (center), and **Depth Buffer** (right).

<img src="docs/assets/universalis-3d-lab-render.png" width="100%" alt="Three-panel triptych showing lit shaded 3D voxel canyon, world-space normal debug view, and depth buffer view.">

<details>
<summary><b>Earlier Horizon Observatory &amp; V2Reachable captures</b></summary>

<img src="docs/assets/horizon-contact-sheet.png" width="100%" alt="Six Vulkan captures showing a coast, a region boundary before and after excavation, residency, a reopened staircase and a pristine twin.">

<img src="docs/assets/worldforge-sections.svg" width="100%" alt="Two sampled Continental cross-sections showing the surface, cave networks and deep strata.">

</details>

<img src="docs/brand/rift.svg" width="100%" alt="">

## Performance & evidence

All host measurements on **Windows 11 `x86_64`, Intel Core i9-14900HX, NVIDIA RTX 4070 Laptop GPU** against **`v0.3.0`**:

| Measurement | Result | Notes |
| --- | ---: | --- |
| **1,048,576** edits (cold reopen, 2 processes) | `1.75 s` write / `1.13 s` verify | `3.01 MiB` disk, `5.00 MiB` tracked peak, `startup_files=3`, **`0` mismatches** |
| **10,000,000** edits (cold reopen, 2 processes) | `13.40 s` write / `5.71 s` verify | `20,195,988 B` disk, `10.00 MiB` tracked peak, `startup_files=3`, **`0` mismatches** |
| **10,000-seed** descriptor survey | `496.1 ms` | `10,000/10,000` bounded, `max=12,752 B`, `left=5,022 / right=4,969` |
| **RTX 4070** Vulkan compute dispatch | `PASS` | `cosmo_render.comp.spv` (`9,920 B`), `sentinel255=(255,0,255)` readback verified |
| **Resonance Audio Lab** (48 kHz stereo PCM) | `4 WAVs` | `open_rms=0.0391`, `occ_rms=0.0092 (tiles=4)`, `cav_rms=0.0373 (encl=0.82)` |
| **Universalis 3D Lab** (2 bricks, `EU3D` v1) | `2,048 tris` | `8,192` round-tripped edits, full 6-face neighbor-culled mesh + seam negative control |

Engine-tracked memory counters exclude driver, JNI, and OS RSS allocations. See [Infinitum acceptance](docs/infinitum-acceptance.md) · [v0.3.0 release notes](docs/release-v0.3.0.md) · [Changelog](CHANGELOG.md).

<img src="docs/brand/rift.svg" width="100%" alt="">

## Vesperwake

EIDOLITH began in [Vesperwake at 7c798f1](https://github.com/ShamelesAbyss/Vesperwake/commit/7c798f131700371002f8e45970d7b1af45032b74). The optional `vesperwake-adapter` isolates legacy game compatibility while keeping new games decoupled.

[Origin and compatibility](docs/origin.md) · [Vesperwake](https://github.com/ShamelesAbyss/Vesperwake) · [EIDOLITH Diagnostics](https://github.com/ShamelesAbyss/EIDOLITH-Diagnostics) · [Brand artwork](docs/brand)

<img src="docs/brand/nadir.svg" width="100%" alt="Shameless Abyss">

<p align="center"><i>In loving memory of <a href="https://github.com/ShamelesAbyss/Ashlan-Eternal-Memory">Ashlan Haley Rapponotti</a></i><br>June 21, 2003 · November 13, 2026</p>

### In Loving Memory of Ashlan Haley Rapponotti

*June 21, 2003 – November 13, 2026*

For the beautiful woman who listened to my passions, believed in me, and made my world a happier place simply by being part of it.

Every creation, every discovery, and every milestone reached carries a piece of my heart dedicated to you.

**Forever loved. Forever missed. Forever remembered.** 💜
