<p align="center"><img src="docs/eidolith-banner.svg" alt="EIDOLITH — From mathematics, worlds emerge." width="100%"></p>

<p align="center">
  <a href="https://github.com/ShamelesAbyss/EIDOLITH/releases/tag/v0.1.0-long-horizon"><img src="https://img.shields.io/badge/RELEASE-v0.1.0--THE_LONG_HORIZON-9B72CF?style=for-the-badge" alt="Release v0.1.0"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/LICENSE-Apache_2.0-C9A66B?style=for-the-badge" alt="Apache 2.0"></a>
  <img src="https://img.shields.io/badge/RUST-Core_(Zero_Deps)-34243F?style=for-the-badge&logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/C%2B%2B17-Native-7654B5?style=for-the-badge&logo=cplusplus" alt="C++17">
  <img src="https://img.shields.io/badge/VULKAN-1.1%2B-34243F?style=for-the-badge&logo=vulkan" alt="Vulkan">
  <img src="https://img.shields.io/badge/ANDROID-ARM64_(16KB)-7654B5?style=for-the-badge&logo=android" alt="Android ARM64">
  <a href="https://github.com/ShamelesAbyss/EIDOLITH/actions"><img src="https://img.shields.io/badge/CI-GitHub_Actions-2D6A4F?style=for-the-badge&logo=githubactions" alt="CI"></a>
</p>

<p align="center">
  <a href="https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-Horizon-Lab-v0.1.0-arm64.apk">
    <img src="https://img.shields.io/badge/DOWNLOAD_ANDROID_APK-EIDOLITH_Horizon_Lab_v0.1.0_(ARM64)-E7B76D?style=for-the-badge&logo=android&logoColor=090810" alt="Download EIDOLITH Horizon Lab APK">
  </a>
</p>

<p align="center">
  <b>MATHEMATICS · PROCEDURAL WORLDS · STREAMING · PERSISTENCE · VULKAN</b><br>
  <a href="#downloads">Downloads</a> · <a href="#visual-gallery">Gallery</a> · <a href="#architecture">Architecture</a> · <a href="#performance--evidence">Evidence</a> · <a href="#getting-started">Getting Started</a> · <a href="#roadmap">Roadmap</a> · <a href="#vesperwake">Vesperwake</a>
</p>

---

## What is EIDOLITH?

**EIDOLITH** is an independent, open-source procedural game engine built by **Shameless Abyss** — designed to make **enormous, editable, persistent worlds practical on constrained hardware**.

Its safe Rust core (`#![forbid(unsafe_code)]`, **zero external crate dependencies**, MSRV 1.70) pairs with native C++17, versioned C ABIs, Vulkan 1.1+ rendering, and Android JNI to decouple **world size**, **lifetime edit count**, **resident memory**, and **single-frame work**.

> **Early-Development Release Notice:** `v0.1.0 — THE LONG HORIZON` is EIDOLITH's first official public engine release. Core deterministic math, paging, crash recovery, C/C++ SDKs, and hardware Vulkan compute readback are verified on host; Android foldable 120 Hz pacing and post-fix swapchain behavior are explicitly tracked as awaiting physical re-test (see [Physical Fold Observations](#physical-fold-observations)).

---

## Downloads

| Artifact | Platform | Description |
| :--- | :--- | :--- |
| **[`EIDOLITH-Horizon-Lab-v0.1.0-arm64.apk`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-Horizon-Lab-v0.1.0-arm64.apk)** | **Android ARM64 (API 26+)** | **Flagship interactive app** — direct Vulkan, Titanic worlds, editing, persistence, 7 stress presets, live HUD & JSON/TXT exports (`16 KiB` aligned) |
| [`EIDOLITH-SDK-v0.1.0-Windows-x86_64.zip`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-SDK-v0.1.0-Windows-x86_64.zip) | Windows x86_64 | Prebuilt `eidolith_ffi.lib` (`horizon-v2`), C ABI headers, C11/C++17 examples, CMake, shaders & quickstart |
| [`EIDOLITH-SDK-v0.1.0-Linux-x86_64.tar.gz`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-SDK-v0.1.0-Linux-x86_64.tar.gz) | Linux x86_64 | Prebuilt `libeidolith_ffi.a` (`horizon-v2`), C ABI headers, C11/C++17 examples, CMake, shaders & quickstart |
| [`EIDOLITH-SDK-v0.1.0-Android-arm64.zip`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-SDK-v0.1.0-Android-arm64.zip) | Android `arm64-v8a` | Prebuilt `libeidolith_ffi.a` (`horizon-v2`), JNI/Vulkan surface presenter sample, 16 KiB CMake config |
| [`EIDOLITH-Observatory-v0.1.0.zip`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-Observatory-v0.1.0.zip) | Windows x86_64 + Vulkan | Compiled Vulkan compute Observatory, SPIR-V shader, readback verifier & captures |
| [`EIDOLITH-Engine-v0.1.0-Source.zip`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-Engine-v0.1.0-Source.zip) | Source | Clean source snapshot of this release |
| [`EIDOLITH-Documentation-v0.1.0.zip`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-Documentation-v0.1.0.zip) | Docs | Full specification, storage format, recovery, Discovery & SDK guides |
| [`EIDOLITH-Benchmark-Results-v0.1.0.zip`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/EIDOLITH-Benchmark-Results-v0.1.0.zip) | Data | Raw 1M-edit logs, Performance Lab A–J before/after, GPU readback evidence |
| [`SHA256SUMS`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.1.0-long-horizon/SHA256SUMS) | Checksums | Verified SHA-256 digests for every release artifact |

---

## Visual Gallery

All imagery below is **generated directly by EIDOLITH** — zero mockups, zero concept art.

### 1. Hardware Vulkan Observatory — Edit, Evict, Reopen & Twin Isolation

Rendered on **NVIDIA GeForce RTX 4070 Laptop GPU** via the standalone `eidolith_horizon_v2` SDK and Vulkan compute shader (`horizon_render.comp`):

<p align="center">
  <img src="docs/assets/horizon-contact-sheet.png" alt="EIDOLITH Long Horizon Vulkan Observatory Contact Sheet" width="100%">
</p>

| Panel | Description |
| :--- | :--- |
| **Top-Left · Coastal Vista** | Continental terrain with atmospheric sky gradient, rim-lit soil ridges, sandy shores, banded strata, and subterranean caves |
| **Top-Center · Before Edit** | Exact `256×256` durable region seam (gold) and `32×32` streaming chunk grid (cyan) across `x = 0` |
| **Top-Right · After Edit** | Region-spanning trench, glowing Aetherstone/Obsidian diagonal stair, and vertical Sand beacon crossing `x = -1..0` |
| **Bottom-Left · Residency Overlay** | Loaded clean regions (green) vs dirty edited swath (amber) |
| **Bottom-Center · Cold Reopen** | Traveled **18,000 tiles away**, saved durably, closed session, reopened cold — **bit-exact** frame match |
| **Bottom-Right · Same-Seed Twin** | Different World ID sharing the exact same seed — identical geology, **zero edits leaked** |

### 2. Full-World Geological Cross-Sections (WorldForge Continental)

Two seeded full-world cross-sections generated deterministically by `worldforge_atlas` (one nearest-sampled tile per pixel — matter, habitats, growth, and deposits):

<p align="center">
  <img src="docs/assets/worldforge-sections.svg" alt="WorldForge full-world geological cross-sections" width="100%">
</p>

### 3. Multi-Seed Discovery Gap — `V1Legacy` vs `V2Reachable`

Blind-walk exploration and reachability witness comparison across seeds `10022`, `10030`, and `10015` (left: `V1Legacy`, right: `V2Reachable`; `+` marks spawn, magenta marks reachable target site):

<p align="center">
  <img src="docs/assets/discovery-multi-seed.png" alt="WorldForge III multi-seed discovery comparison" width="90%">
</p>

---

## Architecture

```mermaid
flowchart TD
    H["Host App / Android Horizon Lab<br/>Input · Surface · Lifecycle · UI"] --> N["NEXUS<br/>C ABI v1 / Horizon ABI v2 · JNI"]
    N --> HZ["HORIZON (opt-in)<br/>Worker Pool · LRU/SLRU · RAII Budgets"]
    N --> K["KINETIC / STRATA<br/>Fixed-step Simulation · Base Terrain"]
    HZ --> WF["WORLDFORGE I–III<br/>Continental · Character · Ecology · Discovery"]
    HZ --> ST["EHS1 Transactional Store<br/>EHPG v1 Sparse/Dense · Atomic CURRENT · Recovery"]
    K --> L["LUMEN / Observatory<br/>C++17 · Vulkan 1.1+"]
    HZ --> L
    K --> R["RESONANCE<br/>Native Audio · AAudio"]
    K --> A["AEGIS<br/>Integrity & Verification"]
    L --> V["VELOCITY / SENTINEL<br/>Pacing · Telemetry · Offline Reports"]
    R --> V
    classDef core fill:#251735,stroke:#b18ae8,color:#f4eaff
    classDef native fill:#30251e,stroke:#d8ad70,color:#ffe4bd
    classDef opt fill:#182b3a,stroke:#6ec1e4,color:#e4f7ff
    class H,N,K,A,V core
    class L,R native
    class HZ,WF,ST opt
```

### Engine Subsystems

| Subsystem | Language | Responsibility |
| :--- | :--- | :--- |
| **WORLDFORGE I · Continental** | Rust | Continuous integer-lattice terrain (`Tiny` 1024×512 → `Titanic` 131,072×4,096), oceans, climate provinces, deep strata, caves, ecology |
| **WORLDFORGE II · Living Landscapes** | Rust / C++17 / Vulkan | Bounded `[material, moisture, light, geology]` render snapshots, terrain character metrics, Vulkan compute shading & byte-exact readback |
| **WORLDFORGE III · Discovery Gap** | Rust | Route oracle, step-verified traversal witnesses, Bresenham LOS blind walkers, opt-in `V2Reachable` placement (`100.0%` supported) |
| **WORLDFORGE IV · Long Horizon** | Rust | Multi-worker streaming runtime, 10-category RAII `BudgetLedger`, LRU/SLRU cache, leading-edge prefetch, `EHPG` v1 sparse/dense paging, `EHS1` transactional multi-region commits, crash recovery, `EWFG`/`EHSA` migration, read-only `RecoveryInspector` |
| **KINETIC / STRATA** | Rust | Fixed-step world/actor updates, legacy `WorldSession` (`MAX_EDITS = 262,144` preserved) |
| **LUMEN / Observatory** | C++17 / Vulkan 1.1+ | Direct Vulkan swapchain presenter (`VK_KHR_android_surface`), compute shader renderer, GPU readback harness |
| **NEXUS** | Rust / C / JNI | Versioned C ABIs (`worldforge_v1`, `horizon_v2`, `engine_v2`, `runtime_v2`, `frame_v1`) |
| **RESONANCE** | C++ / AAudio | Native mixer, spatial cues, procedural ambience |
| **VELOCITY / SENTINEL / AEGIS** | Rust / C++ | Frame pacing, percentiles, exportable JSON/TXT telemetry, integrity checks |

---

## Performance & Evidence

### 1,048,576-Edit Fresh-Process Verification (Desktop Host)

Titanic Continental world (`131,072 × 4,096`), 64 widely separated regions (65,536 tiles wide), **max 8 of 64** edit pages resident in RAM:

| Metric | Measured Result |
| :--- | ---: |
| Distinct changed cells written & committed | **1,048,576** (`rejected=0`) |
| Verified individually in a **fresh child process** | **1,048,576 / 1,048,576 (0 mismatches)** |
| Untouched neighbor cells verified | **1,024 / 1,024 (0 mismatches)** |
| Peak controlled engine memory | **5.00 MiB** (`5,243,392` bytes) |
| Total disk footprint | **3.01 MiB** (`3,158,518` bytes · **3.01 B/edit**) |
| Files opened at cold startup | **3 files** (`STORE_META`, `CURRENT`, active root) |
| Final multi-region checkpoint | **28.93 ms** |
| Write / Fresh-verify wall time | **1.70 s / 1.19 s** |

### Performance Lab Traces A–J (Host, Intel i9-14900HX, Release)

| Trace | Result | Highlight |
| :--- | :--- | :--- |
| `A_QUIET_RIDGE` | `idle_reads=0, idle_writes=0, q=0` | Zero background churn when idle |
| `B_CROSSING (lead, 4w)` | `p50=3.04 ms · p95=4.11 ms · max=4.54 ms · hit=0.720` | Within 120 Hz (`8.33 ms`) frame budget (vs `sym 4w`: `p95=11.78 ms`, `hit=0.156`) |
| `C_OSCILLATION` | `p50=1.03 ms · p95=1.08 ms · max=1.63 ms` | Clean cancellation (`84`) & coalescing (`34`) |
| `D_VERTICAL_SHAFT` | `p50=4.65 ms · p95=12.53 ms · max=27.88 ms` | Fixed from `5000.29 ms` after `dropped_keys` conservation fix |
| `E_CARTOGRAPHER (SLRU)` | `fav p50=0.34 ms · p95=0.49 ms · 582 evict` | 33% faster p95 on favorites vs LRU (`0.73 ms`, `603` evict) |
| `F_EDITOR (2,048 edits)` | `5.22 B/edit · ckpt p95=5.90 ms` | Compact sparse page encoding |
| `G_TWINS` | `wrong_world_publications=0` | Complete same-seed twin isolation |
| `I_INTERRUPTED_HISTORY` | `7 fault points + 5 child exit(99) kills` | Zero mixed revisions; post-receipt rev always survives |
| `J_LONG_HAUL (5s)` | `884 cycles · p95=13.24 ms · peak=385 KiB` | Flat memory curve |

### WorldForge III Discovery Paired Evaluation (`n = 3,584` worlds across 7 sizes)

| Policy | Supported / Generated | Blind Walk p50 / p95 / Worst | Unresolved | Oracle Reached / Sampled |
| :--- | ---: | ---: | ---: | ---: |
| `V1Legacy` | 291,800 / 301,458 (96.8%) | 140 / 342 / 1,086 | 2 | 212 / 224 (12 budget-exhausted) |
| **`V2Reachable`** | **343,630 / 343,630 (100.0%)** | **120 / 230 / 484** | **0** | **220 / 224 (4 budget-exhausted)** |

### Physical Fold Observations

The owner personally ran WorldForge IV (`v0.2.0`) on a **Google Pixel 10 Pro Fold (Tensor G5 / GrapheneOS)** and reported:
- GPU: **PowerVR DXT-48-1536 MC1** (`DIRECT_VULKAN` active, GPU timestamps supported)
- World: **Titanic**, **1,048,631** reported durable edits, **96** resident chunks, **24** cached edit pages, **0** dirty at capture
- Footprint: **~15.29 MiB** tracked logical memory, **~4.35 MiB** storage, thermal status **NONE** at capture
- **3-minute endurance preset completed**

**Critical defect discovered & fixed in `v0.2.1` (included in this release APK):**
- The `v0.2.0` test logged **9,456 presentations and 9,456 swapchain recreations (100% churn)**.
- Root cause: `horizon_vk_surface.cpp` forced `preTransform = IDENTITY` even when SurfaceFlinger reported a rotated `currentTransform`, triggering `VK_SUBOPTIMAL_KHR` every frame, and unconditionally recreated the swapchain on `VK_SUBOPTIMAL_KHR`.
- Fix in `v0.2.1` (`versionCode=3`): matches `caps.currentTransform` natively with CPU pre-rotation on staging upload for cardinal rotations (`0/90/180/270°`), never recreates on `VK_SUBOPTIMAL_KHR` when extent & transform are unchanged, enforces a `250 ms` cooldown, adds full `WindowInsets` padding (no status bar / gesture pill overlap), and pins **`JSON`**/**`TXT`** export buttons in the top bar.
- *Status: Host-verified and cleanly compiled; **post-fix Pixel 10 Pro Fold re-test is pending.** Sustained 120 FPS and independent cold-reopen verification of 1M edits on Android are not yet claimed.*

---

## Getting Started

### Build & Test from Source

```sh
# Safe Rust core + WorldForge I–III (zero external dependencies)
cargo test --manifest-path engine/eidolith/Cargo.toml --locked --offline --release

# Opt-in Horizon streaming, paging, crash recovery & 1M-edit verifier
cargo test --manifest-path engine/eidolith-horizon/Cargo.toml --release
cargo run  --manifest-path engine/eidolith-horizon/Cargo.toml --release --example million_edit_verify -- write  ./tmp_m1 1048576
cargo run  --manifest-path engine/eidolith-horizon/Cargo.toml --release --example million_edit_verify -- verify ./tmp_m1 1048576

# C ABI v1 & v2 (opt-in feature)
cargo test  --manifest-path engine/eidolith-ffi/Cargo.toml --release
cargo build --manifest-path engine/eidolith-ffi/Cargo.toml --release --features horizon-v2
```

See the **[SDK Quick Start](docs/sdk-quickstart.md)** to build independent C11 / C++17 / Android apps without cloning this repository.

---

## Supported Platforms

| Platform | Status | Notes |
| :--- | :--- | :--- |
| **Windows x86_64 (MSVC)** | **Verified** | Full Rust, C ABI v1/v2, staged C++17, RTX 4070 hardware Vulkan Observatory |
| **Linux x86_64 (Ubuntu 24.04 / GCC 13)** | **Verified** | Full Rust, C ABI v1/v2, staged C11/C++17, CI software Vulkan (`lavapipe`) |
| **Android `arm64-v8a` (API 26–35)** | **Verified build · Fold re-test pending** | 16 KiB ELF `LOAD` aligned, direct `VK_KHR_android_surface`, GrapheneOS compatible |

---

## Documentation Index

- **[SDK Quick Start & API Guide](docs/sdk-quickstart.md)**
- **[WorldForge IV: Long Horizon Runtime & Storage Spec (`EHPG`/`EHS1`/`EHSA`)](docs/worldforge-long-horizon.md)**
- **[WorldForge IV: Evidence Index & Acceptance Register (H01–H24)](docs/worldforge-iv-evidence.md)**
- **[WorldForge III: The Discovery Gap](docs/worldforge-discovery.md)**
- **[WorldForge II: Living Landscapes](docs/worldforge-living-landscapes.md)**
- **[WorldForge I: Continental Worlds](docs/worldforge.md)** · **[Atlas](docs/worldforge-atlas.md)**
- **[Android Host Guide](android/README.md)** · **[Origin & Compatibility](docs/origin.md)** · **[Verification Scope](docs/verification.md)** · **[Changelog](CHANGELOG.md)**

---

## Known Limitations

- Post-fix (`v0.2.1`) swapchain recreation & `WindowInsets` verification on physical Pixel 10 Pro Fold is pending owner re-test.
- Horizon Lab's Android renderer performs per-tile shading on CPU and blits via Vulkan staging + `vkCmdBlitImage`; moving shading to a Vulkan compute shader is planned.
- Desktop Observatory runs in headless Vulkan compute & readback capture mode; a live interactive Win32 swapchain window is not yet shipped.
- Extended 30-minute `J_LONG_HAUL` soak is opt-in (`--soak-seconds 1800`); default CI runs a shorter deterministic regression.
- Windows NTFS directory-handle sync is a documented no-op via `std::fs`; Unix executes `sync_all()` on the parent directory and reports `AmbiguousReconcileNeeded` on post-rename sync errors.
- OS RSS reporting reads `/proc/self/status` on Linux; Windows returns `None` to remain zero-dependency.

---

## Roadmap

- **WorldForge V — Deep Time:** geological history simulation, layered erosion & sedimentary strata, subterranean aqueducts/ecosystems, and persistent world epochs. *(Isolated on its own branch after `v0.1.0`.)*
- Android Vulkan compute shading pipeline inside Horizon Lab.
- Interactive desktop swapchain presentation window for the Observatory.
- Optional LZ4/entropy evaluation for dense edit pages.

---

## Vesperwake

**The first world forged with EIDOLITH.**

The engine was extracted from Vesperwake revision `7c798f1`. The game-specific world and save implementation is isolated behind an optional compatibility adapter. Original game artwork, cinematics, player saves and release credentials are excluded from this repository.

The upstream game was exercised on a physical Fold device. That does not certify the standalone sample or future engine integrations.

[Explore Vesperwake](https://github.com/ShamelesAbyss/Vesperwake) · [Origin and compatibility](docs/origin.md) · [EIDOLITH-Diagnostics](https://github.com/ShamelesAbyss/EIDOLITH-Diagnostics) · [License (Apache-2.0)](LICENSE)

---

<p align="center"><b>◈ E I D O L I T H ◈</b></p>
<p align="center"><i>From mathematics, worlds emerge.</i></p>
<p align="center">SHAMELESS ABYSS</p>
