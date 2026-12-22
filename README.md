<p align="center"><img src="docs/brand/zenith.svg" width="100%" alt="EIDOLITH — From mathematics, worlds emerge."></p>

<p align="center">
  <b>Independent procedural game engine by Shameless Abyss</b><br>
  Rust · C11 / C++17 · Vulkan · Android ARM64<br><br>
  <a href="#downloads">Downloads</a> · <a href="#capabilities">Capabilities</a> · <a href="#getting-started">Quick start</a> · <a href="#visual-gallery">Gallery</a> · <a href="#architecture">Architecture</a> · <a href="#performance--evidence">Evidence</a> · <a href="https://github.com/ShamelesAbyss/EIDOLITH/actions">CI</a> · <a href="LICENSE">Apache 2.0</a>
</p>

**Carve a staircase across a region boundary. Break a wet-clay bank beneath a perched lake. Travel thousands of tiles away. Close the process.** When you return, every cut, poured cell, and region commit is still yours — while a second world ID on the exact same seed remains untouched.

EIDOLITH `v0.2.0 | CONVERGENCE` unites **WorldForge I–IV**, **WorldForge VI (Cosmogenesis)**, and **WorldForge VII (Overdrive)** into one standalone, zero-external-dependency Rust engine with portable C11/C++17 SDKs, Vulkan compute verification, and an Android ARM64 runtime.

<p align="center"><img src="docs/brand/eclipse.jpg" width="100%" alt="Eclipse, EIDOLITH brand artwork of a crystal suspended over a lake between two auroras"><br><sub>ECLIPSE &nbsp; / &nbsp; Brand artwork · <a href="#visual-gallery">See real engine output ↓</a></sub></p>

## Downloads

**[v0.2.0 · CONVERGENCE](https://github.com/ShamelesAbyss/EIDOLITH/releases/tag/v0.2.0)** is the latest stable public release.

| Start here | Package |
| --- | --- |
| Build a native host | [Windows x64](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.2.0/EIDOLITH-SDK-v0.2.0-Windows-x86_64.zip) · [Linux x64](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.2.0/EIDOLITH-SDK-v0.2.0-Linux-x86_64.tar.gz) · [Android ARM64](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.2.0/EIDOLITH-SDK-v0.2.0-Android-arm64.zip) |
| Audit the release | [Source](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.2.0/EIDOLITH-Engine-v0.2.0-Source.zip) · [Docs](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.2.0/EIDOLITH-Documentation-v0.2.0.zip) · [Benchmarks](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.2.0/EIDOLITH-Benchmark-Results-v0.2.0.zip) · [Manifest](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.2.0/RELEASE-MANIFEST-v0.2.0.json) · [SHA256SUMS](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.2.0/SHA256SUMS) |
| Explore on Android 8+ | Latest signed public APK: [Horizon Lab v0.1.0 · ARM64](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-Horizon-Lab-v0.1.0-arm64.apk) *(see note below)* |

> **Horizon Lab signing status** · The `v0.2.0` Horizon Lab source (`versionCode = 5`, `versionName = "0.2.0-convergence"`) compiles cleanly and passes 16 KiB ZIP/ELF alignment checks, but QA keystore signing is currently `BLOCKED_EXTERNAL` because the host keystore password is not configured. No unsigned or mismatched-key APK is published as signed.

## Capabilities

| Subsystem | Status | Scope |
| --- | --- | --- |
| **WorldForge I–IV** (Continental, Living Landscapes, Discovery, Long Horizon) | **Supported (2D)** | Bounded `Tiny`–`Titanic` (`131,072 × 4,096`), `EHS1` atomic store, `V2Reachable` placement |
| **WorldForge VI** (Cosmogenesis `WorldPlan`, 32 `CosmoMatter`, 35 staged passes, `AlchemySolver`, `EHS2`) | **Opt-in (`cosmogenesis-v4`)** | Progressive `execute_staged_rect()`, exact integer mass conservation, fault-tested `EHS2` commits |
| **WorldForge VII** (Overdrive `RevisionedViewCache`, incremental RGB lighting, `ActiveAlchemySolver`, `EcologySim`, `FlightRecorder`) | **Opt-in / Integrated** | View cache & flight recorder wired into `cosmogenesis-v4`; schedule-invariant ecology; 0-residual active frontier |
| **Native SDKs** (C11, C++17 RAII, Android `arm64-v8a`) | **Supported** | Clean-room verified on Windows MSVC & Linux GCC/G++ with zero repo dependency |
| **Vulkan Compute** (`cosmo_render.comp.spv`) | **Verified (RTX 4070)** | Real GPU dispatch & pixel readback; not a full-frame interactive renderer claim |
| **OpenFrontier** (±950M origin rebasing) | **Experimental** | Coordinate-rebased open horizontal mode |
| **3D Brick Volume** (`eidolith-cosmogenesis-3d`) | **Prototype Only** | Standalone data/mesh feasibility crate; excluded from 2D Android builds |
| **Physical Fold qualification** | **Unmeasured on v0.2.0** | Requires owner Pixel 10 Pro Fold (GrapheneOS, touch-only) |

## Getting started

### Generate two worlds

From the repository root, run the atlas generator (zero external Rust crate dependencies):

```sh
cargo run --manifest-path engine/eidolith/Cargo.toml --offline --locked --release --example worldforge_atlas -- seeds.svg 82 -17
```

[Atlas options](docs/worldforge-atlas.md) · [SDK quick start for C11 and C++17](docs/sdk-quickstart.md) · [Convergence acceptance ledger](docs/convergence-acceptance.md) · [Android host guide](android/README.md)

<details>
<summary><b>Run the test suite, 1M and 10M cold-process checks</b></summary>

```sh
cargo test --manifest-path engine/eidolith/Cargo.toml --locked --offline --release
cargo test --manifest-path engine/eidolith-horizon/Cargo.toml --locked --offline --release
cargo test --manifest-path engine/eidolith-ffi/Cargo.toml --locked --offline --release --features horizon-v2,cosmogenesis-v4
cargo test --manifest-path engine/eidolith-cosmogenesis-3d/Cargo.toml --locked --offline --release

# 1,048,576 distinct edits (two separate OS processes)
store=$(mktemp -d)
cargo run --manifest-path engine/eidolith-horizon/Cargo.toml --locked --offline --release --example million_edit_verify -- write "$store" 1048576
cargo run --manifest-path engine/eidolith-horizon/Cargo.toml --locked --offline --release --example million_edit_verify -- verify "$store" 1048576

# 10,000,000 distinct edits (two separate OS processes)
store10=$(mktemp -d)
cargo run --manifest-path engine/eidolith-horizon/Cargo.toml --locked --offline --release --example verify_10m_overdrive -- write "$store10"
cargo run --manifest-path engine/eidolith-horizon/Cargo.toml --locked --offline --release --example verify_10m_overdrive -- verify "$store10"
```

Look for `verified=1048576 mismatches=0` and `verified=10000000 mismatches=0 sentinel_ok=true`.

</details>

<img src="docs/brand/rift.svg" width="100%" alt="">

## Visual gallery

### Four Cosmogenesis worlds (v0.2.0 engine output)

Sampled directly from `cosmogenesis_survey` on `v0.2.0` (`-71432969`, `10007`, `10022`, `20261220`): tilted strata, fault offsets, perched lakes over wet clay, buried halls, fracture networks, dissolution chambers, dedicated coastal shelves, sky islands, and deep thermal pockets.

<img src="docs/assets/cosmogenesis-seed-gallery.png" width="100%" alt="2x2 grid of four generated Cosmogenesis worlds showing faults, strata, perched lakes, caves, oceans, sky islands, and deep lava pockets.">

### Detached C++17 client — before & after excavation

Rendered by [`native/cosmogenesis-cpp/second_client.cpp`](native/cosmogenesis-cpp/second_client.cpp) linking only `eidolith_ffi.lib` and `eidolith_cosmogenesis.hpp` — alternate amber pack (left) vs default pack after cutting a diagonal survey shaft through the fossil shell band (right).

<img src="docs/assets/cosmogenesis-second-client-before-after.png" width="100%" alt="Side-by-side output from the detached C++17 second client showing before (amber pack) and after (default pack with excavated shaft).">

### One seed, two histories (Horizon Vulkan Observatory)

<img src="docs/assets/horizon-contact-sheet.png" width="100%" alt="Six Vulkan captures showing a coast, a region boundary before and after excavation, residency, a reopened staircase and a pristine twin.">

**Top row** · Coast to seam at `x = −1 → 0`, with a trench, staircase, and sand marker crossing the boundary. **Bottom row** · Edited regions highlighted, cold-reopened staircase matching byte for byte, and untouched same-seed twin.

<details>
<summary><b>Subsurface cross-sections &amp; V2Reachable placement</b></summary>

<img src="docs/assets/worldforge-sections.svg" width="100%" alt="Two sampled Continental cross-sections showing the surface, cave networks and deep strata.">

<img src="docs/assets/discovery-multi-seed.png" width="100%" alt="Paired legacy and reachable placement maps for seeds 10022, 10030 and 10015.">

Across 3,584 worlds, `V2Reachable` lowered median blind-walk distance from **140 to 120 steps** ([paired evaluation](docs/worldforge-discovery.md)).

</details>

<img src="docs/brand/rift.svg" width="100%" alt="">

## Architecture

| Layer | Responsibility |
| --- | --- |
| [WorldForge](docs/worldforge.md) | `WorldDescriptor` (`ECDS` v1), bounded `WorldPlan`, 35-stage progressive pipeline (`execute_staged_rect`), geology, voids, climate, habitats, and `V2Reachable` placement |
| [Horizon](docs/worldforge-long-horizon.md) | 32 × 32 chunk streaming, 256 × 256 edit paging, `EHS1` & `EHS2` atomic multi-region stores, crash/fault recovery, and 10-category `BudgetLedger` |
| [Alchemy & Overdrive](docs/convergence-acceptance.md) | Fixed-step mass-conserving cellular simulation, `ActiveAlchemySolver`, incremental RGB lighting, schedule-invariant `EcologySim`, `RevisionedViewCache`, and `FlightRecorder` |
| [Rust core](engine/eidolith/src/lib.rs) | Safe Rust (`#![forbid(unsafe_code)]`), fixed-step kinetics, `Resonance` audio mixer, visibility, and telemetry; zero external dependencies |
| [Native SDK](engine/eidolith-ffi) | Versioned C ABI (`WorldForgeV1`, `horizon-v2`, `cosmogenesis-v4`) and C++17 RAII wrappers |
| [Horizon Lab](android/horizon-lab) | Android ARM64 surface, touch/rotation handling, stress presets, and report export |
| [3D Prototype](engine/eidolith-cosmogenesis-3d) | Isolated density-field brick volume feasibility crate (excluded from 2D Android) |

## Performance & evidence

All host figures measured on **Windows 11 `x86_64`, Intel Core i9-14900HX, NVIDIA RTX 4070 Laptop GPU** against `v0.2.0`:

| Measurement | Result | Notes |
| --- | ---: | --- |
| **1,048,576** edits (cold reopen, 2 processes) | `1.63 s` write / `1.09 s` verify | `3.01 MiB` disk, `5.00 MiB` tracked peak, `startup_files=3`, **`0` mismatches** |
| **10,000,000** edits (cold reopen, 2 processes) | `13.44 s` write / `5.77 s` verify | `20,195,988 B` disk, `10.00 MiB` tracked peak, `startup_files=3`, **`0` mismatches** |
| **10,000-seed** descriptor survey | `469.39 ms` | `10,000/10,000` bounded, `max=12,752 B`, `left=5,022 / right=4,969` |
| **RTX 4070** Vulkan compute dispatch | `PASS` | `cosmo_render.comp.spv` (`9,920 B`), `sentinel255=(255,0,255)` readback verified |
| **Rotation / suboptimal storm** (C++17 host) | `10,000` accepted / `1` recreate | Verified on fold+resize change with concurrent reader/switcher threads |

Engine-tracked memory counters exclude driver, JNI, and OS RSS allocations. See [Convergence acceptance](docs/convergence-acceptance.md) · [Release notes](docs/release-v0.2.0.md) · [Changelog](CHANGELOG.md).

<img src="docs/brand/rift.svg" width="100%" alt="">

## Roadmap — Operation Infinitum

- **Shipped in `v0.2.0 | CONVERGENCE`:** Unified WorldForge I–IV + VI + VII, Audit A–H fixes, 1M & 10M cold-process edit proofs, RTX 4070 compute dispatch, clean-room Windows/Linux/Android SDKs.
- **Next (Part II vertical slice, separate PR):** **Resonance** terrain acoustics & WAV export lab, **Kinetics** 2D rigid-body/swept-CCD spine, and **Universalis U1** full 6-face neighbor-culled 3D voxel mesher.
- **External qualification pending:** Re-signing Horizon Lab `vc5+` APK once keystore credentials are provided, and physical Pixel 10 Pro Fold (GrapheneOS) touch-only run.

## Vesperwake

EIDOLITH began in [Vesperwake at 7c798f1](https://github.com/ShamelesAbyss/Vesperwake/commit/7c798f131700371002f8e45970d7b1af45032b74). The optional `vesperwake-adapter` isolates legacy game compatibility while keeping new games decoupled.

[Origin and compatibility](docs/origin.md) · [Vesperwake](https://github.com/ShamelesAbyss/Vesperwake) · [EIDOLITH Diagnostics](https://github.com/ShamelesAbyss/EIDOLITH-Diagnostics) · [Brand artwork](docs/brand)

<img src="docs/brand/nadir.svg" width="100%" alt="Shameless Abyss">

<p align="center"><i>In loving memory of <a href="https://github.com/ShamelesAbyss/Ashlan-Eternal-Memory">Ashlan Haley Rapponotti</a></i><br>June 21, 2003 · November 13, 2026</p>
