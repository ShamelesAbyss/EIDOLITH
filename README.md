<p align="center">
  <img src="docs/eidolith-banner.svg" alt="EIDOLITH · From mathematics, worlds emerge." width="100%">
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-a98ae3?style=flat-square" alt="Apache 2.0"></a>
  <img src="https://img.shields.io/badge/engine-0.1.0-7254a0?style=flat-square" alt="Engine version 0.1.0">
  <img src="https://img.shields.io/badge/graphics-Vulkan-5866a0?style=flat-square" alt="Vulkan">
  <img src="https://img.shields.io/badge/host-Android-548998?style=flat-square" alt="Android host">
</p>

**EIDOLITH** is a procedural game engine from **Shameless Abyss**, first built to power Vesperwake. Rust owns simulation and events. C++ and Vulkan draw the world. Android provides the surface, input, and lifecycle. The engine repository contains no Vesperwake art, cinematics, player saves, or release credentials.

## Inside the engine

| Layer | Responsibility |
| --- | --- |
| **KINETIC / STRATA** | Fixed-step simulation, tiles and streamed chunks, world edits and render snapshots. |
| **LUMEN** | Batched Vulkan terrain and scene quads, resident textures, shader sources, and generation-aware surface retirement. |
| **NEXUS** | Versioned C interfaces and an Android JNI host. |
| **RESONANCE** | Native mixer, spatial cues, procedural music and ambience, and Android AAudio output. |
| **VELOCITY / SENTINEL** | Pacing, queue and frame diagnostics, and exportable offline evidence. |
| **AEGIS** | Save and runtime integrity facilities; not a substitute for platform security. |

## Build a first frame

With Rust and a C++17 compiler:

```sh
cargo test --manifest-path engine/eidolith/Cargo.toml --locked --offline --release
cargo test --manifest-path engine/eidolith-ffi/Cargo.toml --locked --offline --release
bash tools/check-contracts.sh
```

The desktop sample uses its own test graphics. On Linux with Vulkan headers, a loader, and a Vulkan driver:

```sh
cargo build --manifest-path engine/eidolith-ffi/Cargo.toml --locked --offline --release
cmake -S engine/eidolith-client-demo -B build/client
cmake --build build/client
mkdir -p build/frames
build/client/eidolith_client_demo build/frames
```

See the [Android host](android/README.md), [provenance and compatibility notes](docs/origin.md), and [verification scope](docs/verification.md). The standalone [EIDOLITH-Diagnostics](https://github.com/ShamelesAbyss/EIDOLITH-Diagnostics) utility remains separate from the engine's embedded telemetry.

## Versioning

The engine starts at **0.1.0**, separately from Vesperwake releases. Use the [changelog](CHANGELOG.md) and pin an engine revision when integrating upgrades. Treat the 0.x API as evolving: qualify ABI changes, saved-world behavior, and the exact target-device renderer before updating a game.

**From mathematics, worlds emerge.**
