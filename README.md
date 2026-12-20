<p align="center"><img src="docs/eidolith-banner.svg" alt="EIDOLITH · From mathematics, worlds emerge." width="100%"></p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/LICENSE-Apache_2.0-C9A66B?style=for-the-badge" alt="Apache 2.0"></a>
  <img src="https://img.shields.io/badge/ENGINE-0.1.0-7654B5?style=for-the-badge" alt="Engine 0.1.0">
  <img src="https://img.shields.io/badge/RUST-Core-34243F?style=for-the-badge&logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/C%2B%2B17-Native-7654B5?style=for-the-badge&logo=cplusplus" alt="C++17">
  <img src="https://img.shields.io/badge/VULKAN-Graphics-34243F?style=for-the-badge&logo=vulkan" alt="Vulkan">
  <img src="https://img.shields.io/badge/ANDROID-Host-7654B5?style=for-the-badge&logo=android" alt="Android">
</p>

<p align="center"><b>MATHEMATICS · SIMULATION · RENDERING · RESONANCE</b></p>
<p align="center"><a href="#architecture">Architecture</a> · <a href="#engine-systems">Systems</a> · <a href="#first-frame">First frame</a> · <a href="#verification">Verification</a> · <a href="#vesperwake">Vesperwake</a></p>

---

## The engine

**EIDOLITH** is an independently maintained procedural game engine by **Shameless Abyss**, born from the development of Vesperwake. Its hybrid architecture combines Rust simulation with native C++17 and Vulkan graphics, connected through versioned C interfaces and Android JNI.

The objective is a reusable foundation for living worlds: deterministic simulation, procedural terrain, native rendering, audio and measurable runtime behavior. The engine is in early development; its 0.x interfaces are evolving.

## Architecture

```mermaid
flowchart TD
    H["Android host · input / surface / lifecycle"] --> N["NEXUS · C ABI / JNI"]
    N --> K["KINETIC / STRATA · Rust simulation"]
    K --> L["LUMEN · C++17 / Vulkan"]
    K --> R["RESONANCE · native audio"]
    K --> A["AEGIS · integrity"]
    L --> V["VELOCITY / SENTINEL · diagnostics"]
    R --> V
    classDef core fill:#251735,stroke:#b18ae8,color:#f4eaff
    classDef native fill:#30251e,stroke:#d8ad70,color:#ffe4bd
    class H,N,K,A,V core
    class L,R native
```

| Technology | Role |
| :--- | :--- |
| **Rust** | Fixed-step simulation, procedural worlds, world edits, events and render snapshots |
| **C++17** | Native graphics implementation and Vulkan integration |
| **Vulkan / shaders** | Batched GPU rendering, resident textures and scene composition |
| **C ABI / JNI** | Versioned native boundaries and Android host integration |
| **Android / AAudio** | Surface lifecycle, input and native audio output |

## Engine systems

| System | Domain | Responsibility |
| :--- | :--- | :--- |
| **KINETIC** | Simulation | Fixed-step world and actor updates |
| **STRATA** | World | Tiles, streamed chunks, world edits and render snapshots |
| **LUMEN** | Graphics | Batched terrain and scene quads, resident textures, shader sources and generation-aware surface retirement |
| **NEXUS** | Interoperability | Versioned C interfaces and Android JNI |
| **RESONANCE** | Audio | Native mixer, spatial cues, procedural music, ambience and AAudio |
| **VELOCITY / SENTINEL** | Diagnostics | Pacing, queue and frame diagnostics, exportable offline evidence |
| **AEGIS** | Integrity | Save and runtime integrity facilities; not a substitute for platform security |

## First frame

With Rust and a C++17 compiler:

```sh
cargo test --manifest-path engine/eidolith/Cargo.toml --locked --offline --release
cargo test --manifest-path engine/eidolith-ffi/Cargo.toml --locked --offline --release
bash tools/check-contracts.sh
```

### Desktop Vulkan sample

On Linux with Vulkan headers, a loader and a Vulkan driver:

```sh
cargo build --manifest-path engine/eidolith-ffi/Cargo.toml --locked --offline --release
cmake -S engine/eidolith-client-demo -B build/client
cmake --build build/client
mkdir -p build/frames
build/client/eidolith_client_demo build/frames
```

The sample uses independent test graphics. See the [Android host guide](android/README.md) for mobile integration.

## Verification

| Qualification | Extraction evidence |
| :--- | :--- |
| Rust core | 82 default checks / 84 with compatibility adapter |
| Rust FFI | Six release checks per feature configuration |
| Native contracts | C++17 warnings-as-errors, UBSan and ABI layout checks passed |
| Neutral Rust example | Deterministic world, actor, camera and audio exercise |
| Desktop Vulkan sample | Compiled and linked; actual rendering requires driver-backed validation |
| Android bridge | Kotlin/JNI declaration parity checked |
| Publication audit | Source allowlist and credential/private-data checks passed |

These are extraction results, not live CI status or hardware performance claims. Standalone Android device qualification is separate from Vesperwake's physical testing.

[Verification scope](docs/verification.md) · [GitHub Actions](https://github.com/ShamelesAbyss/EIDOLITH/actions) · [EIDOLITH-Diagnostics](https://github.com/ShamelesAbyss/EIDOLITH-Diagnostics)

## Vesperwake

**The first world forged with EIDOLITH.**

The engine was extracted from Vesperwake revision `7c798f1`. The game-specific world and save implementation is isolated behind an optional compatibility adapter. Original game artwork, cinematics, player saves and release credentials are excluded from this repository.

The upstream game was exercised on a physical Fold device. That does not certify the standalone sample or future engine integrations.

[Explore Vesperwake](https://github.com/ShamelesAbyss/Vesperwake) · [Origin and compatibility](docs/origin.md)

## Independent evolution

EIDOLITH begins at **0.1.0**, with its own versioning and changelog. Games should pin a qualified engine revision and verify ABI compatibility, saved-world behavior and target-device rendering before adopting upgrades.

[Changelog](CHANGELOG.md) · [License](LICENSE)

---

<p align="center"><b>◈ E I D O L I T H ◈</b></p>
<p align="center"><i>From mathematics, worlds emerge.</i></p>
<p align="center">SHAMELESS ABYSS</p>
