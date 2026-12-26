<p align="center"><img src="docs/brand/zenith.svg" width="100%" alt="EIDOLITH — From mathematics, worlds emerge."></p>

<p align="center">
  <b>EIDOLITH v0.5.0 | NOOSPHERE — The Engine of Evolving Worlds and Artificial Minds</b><br>
  Independent procedural &amp; adaptive-simulation engine by Shameless Abyss<br>
  Pure Safe Rust (<code>#![forbid(unsafe_code)]</code> · Zero External Crates) · C11 / C++17 · Vulkan · Android ARM64<br><br>
  <a href="#downloads">Downloads</a> · <a href="#noosphere-architecture">Architecture</a> · <a href="#capabilities">Capabilities</a> · <a href="#getting-started">Quick start</a> · <a href="#visual-gallery">Gallery</a> · <a href="#performance--evidence">Evidence</a> · <a href="https://github.com/ShamelesAbyss/EIDOLITH/actions">CI</a> · <a href="LICENSE">Apache 2.0</a>
</p>

**From mathematics, worlds emerge. From worlds, intelligence evolves.**

**[EIDOLITH v0.5.0 · NOOSPHERE](docs/release-v0.5.0.md)** transforms EIDOLITH into a unified computational foundation for persistent worlds, ecological processes, and independently adapting artificial organisms — while preserving 100% of **[v0.4.0 · LEVIATHAN](docs/release-v0.4.0.md)**, **[v0.3.0 · INFINITUM](docs/release-v0.3.0.md)**, and **[v0.2.0 · CONVERGENCE](docs/release-v0.2.0.md)** APIs, save formats, and C ABIs.

Six coordinated, zero-dependency, deterministic Rust subsystems ship behind an additive versioned C11/C++17 SDK ([`eidolith_noosphere_v1.h`](engine/eidolith-ffi/include/eidolith_noosphere_v1.h) · [`eidolith_noosphere.hpp`](engine/eidolith-ffi/include/eidolith_noosphere.hpp)):

- **CORTEX** — Shared CSR neural templates, contiguous per-agent state slabs (`632 B/agent` at `20,000` frozen `32n` recurrent agents), `1/2/4/8`-thread bit-exact batching, and masked-softmax three-factor policy-gradient eligibility-trace learning.
- **HYPERION** — Persistent bounded `HyperionExecutor` worker pool (`4.4×` faster than per-call scoped threads at `8t`) with RAII panic-unwind safety and an 8-phase deterministic multi-region scheduler (`Full/Reduced/Dormant/RegionalAggregate`).
- **HEREDITAS** — Versioned `GenomeSchema` (numeric + categorical + dominance), `NeuralGenomeDescriptor`, asexual/sexual recombination, `LineageRegistry`, diversity metrics, and selection/control research harnesses.
- **MNEMOSYNE** — Six bounded typed memory banks, strict privacy boundaries, range-gated social transfer, `MNM1` v2 + `v1 → v2` migration, backward-compatible `BRN1` learner-state persistence, transactional restore, and crash-safe atomic file commits.
- **BIOSPHERE II** — `TopDownElevation` sparse `4096×4096` qualified (`8192×8192` stretch) worlds with monotone hydrology, exact integer conservation, fire/lava/ice/regrowth, directional sensing, `BSP2` sparse deltas, plus `SideViewBiosphereAdapter` over `LivingTerrainWorld2D`.
- **SYNAPSE** — Strictly read-only neural/world snapshots (`+4.7%` overhead with sampled hashing, exact disabled==enabled state hash parity), bounded `GraphPacket` + LUMEN II `OverlayQuad` projection, `FlightRecorder`, and JSON/CSV export.

<p align="center"><img src="docs/brand/eclipse.jpg" width="100%" alt="Eclipse, EIDOLITH brand artwork of a crystal suspended over a lake between two auroras"><br><sub>ECLIPSE &nbsp; / &nbsp; Brand artwork (not real-time engine output) · <a href="#visual-gallery">See real engine output ↓</a></sub></p>

## Downloads

Official **`EIDOLITH v0.5.0 | NOOSPHERE`** packages ([Release page](https://github.com/ShamelesAbyss/EIDOLITH/releases/tag/v0.5.0)):

| Package | Target / Purpose | Download |
| --- | --- | --- |
| **Windows x64 SDK** | MSVC 2022 (`eidolith_ffi.lib` + C11/C++17 headers + examples) | [`EIDOLITH-SDK-v0.5.0-Windows-x86_64.zip`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.5.0/EIDOLITH-SDK-v0.5.0-Windows-x86_64.zip) |
| **Linux x64 SDK** | Ubuntu 24.04 CI (`libeidolith_ffi.a`, `-fsanitize=undefined` verified) | [`EIDOLITH-SDK-v0.5.0-Linux-x86_64.tar.gz`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.5.0/EIDOLITH-SDK-v0.5.0-Linux-x86_64.tar.gz) |
| **Android ARM64 SDK** | NDK `27.2.12479018` (`arm64-v8a`, 16 KiB aligned, zero 3D symbols) | [`EIDOLITH-SDK-v0.5.0-Android-arm64.zip`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.5.0/EIDOLITH-SDK-v0.5.0-Android-arm64.zip) |
| **Engine Source** | Exact tagged `v0.5.0` repository archive | [`EIDOLITH-Engine-v0.5.0-Source.zip`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.5.0/EIDOLITH-Engine-v0.5.0-Source.zip) |
| **Documentation** | Full NOOSPHERE docs, consumer migration guide & release notes | [`EIDOLITH-Documentation-v0.5.0.zip`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.5.0/EIDOLITH-Documentation-v0.5.0.zip) |
| **Benchmark Results** | Raw Grand Trials (incl. 10-min soak), 5-cohort study & LEVIATHAN logs | [`EIDOLITH-Benchmark-Results-v0.5.0.zip`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.5.0/EIDOLITH-Benchmark-Results-v0.5.0.zip) |
| **Release Manifest** | Machine-readable commit, toolchain, sizes & SHA-256 digests | [`RELEASE-MANIFEST-v0.5.0.json`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.5.0/RELEASE-MANIFEST-v0.5.0.json) |
| **Checksums** | Verified SHA-256 digests for all release assets | [`SHA256SUMS`](https://github.com/ShamelesAbyss/EIDOLITH/releases/download/v0.5.0/SHA256SUMS) |

> **Horizon Lab signing & mobile status** · Horizon Lab `v0.5.0` (`versionCode = 8`, `versionName = "0.5.0-noosphere"`) builds cleanly in CI (`:sample:assembleDebug`) with 16 KiB ELF alignment and zero 3D symbols, but QA keystore signing remains **`BLOCKED_EXTERNAL`** (owner-controlled keystore password not configured on build host). Physical Pixel 10 Pro Fold presentation FPS and thermals remain **`UNMEASURED`**.

### Previous immutable releases

- **[v0.4.0 · LEVIATHAN](https://github.com/ShamelesAbyss/EIDOLITH/releases/tag/v0.4.0)** — swept multi-projectile collision, melee/parry combat, articulated bosses, tiered ecosystem AI, reactive terrain, LUMEN II.
- **[v0.3.0 · INFINITUM](https://github.com/ShamelesAbyss/EIDOLITH/releases/tag/v0.3.0)** — Lumen atmosphere, Resonance acoustics & WAV lab, Kinetics 2D, Content Packs, Universalis 3D prototype.
- **[v0.2.0 · CONVERGENCE](https://github.com/ShamelesAbyss/EIDOLITH/releases/tag/v0.2.0)** — WorldForge VI (Cosmogenesis) & VII (Overdrive) consolidation.

## NOOSPHERE Architecture

```text
                HOST / GAME RULES / CONTENT
          (configure, sense, propose, validate, commit)
                           |
      HYPERION — 8-phase scheduler, worker pool, entities, regions
           |                        |                     |
        CORTEX                 BIOSPHERE II       LEVIATHAN core
   (adaptive neural)      (elevation + side-view) (physics/combat/eco)
           |                        |                     |
       MNEMOSYNE               HEREDITAS          WorldForge / ELT1
  (memory + ENCP/MNM1)   (genomes + lineages)    (region storage)
           \______________________/_______________________/
                                  |
                               SYNAPSE
                    (read-only snapshots & packets)
                                  |
                  LUMEN II / C11-C++17 SDK / Android
```

Deep dives: [Architecture](docs/noosphere/NOOSPHERE-ARCHITECTURE.md) · [CORTEX](docs/noosphere/CORTEX-NEURAL-RUNTIME.md) · [HYPERION](docs/noosphere/HYPERION-SIMULATION-SCHEDULER.md) · [HEREDITAS](docs/noosphere/HEREDITAS-NEUROEVOLUTION.md) · [MNEMOSYNE](docs/noosphere/MNEMOSYNE-PERSISTENCE.md) · [BIOSPHERE II](docs/noosphere/BIOSPHERE-II-LARGE-WORLD-SIMULATION.md) · [SYNAPSE](docs/noosphere/SYNAPSE-OBSERVABILITY.md) · [Consumer Migration (Astra & Aliyah)](docs/noosphere/NOOSPHERE-COMPATIBILITY-AND-MIGRATION.md) · [Capability Matrix](docs/noosphere/NOOSPHERE-CAPABILITY-MATRIX.md) · [Acceptance Ledger](docs/noosphere/NOOSPHERE-ACCEPTANCE-LEDGER.md).

## Capabilities

| Subsystem | Status | Scope |
| --- | --- | --- |
| **CORTEX** (`eidolith::cortex`) | **Supported (CPU ref)** | CSR neural templates (`32n..512n`), contiguous slabs, `1/2/4/8t` parity, policy-gradient eligibility traces, `BRN1` persistence |
| **HYPERION** (`eidolith::hyperion`) | **Supported** | Persistent `HyperionExecutor` (panic-safe RAII recovery), 8-phase deterministic tick, atomic migrations, fairness aging |
| **HEREDITAS** (`eidolith::hereditas`) | **Supported** | v1 `recombine_v1` + v2 `GenomeSchema`, dominance, `NeuralGenomeDescriptor`, `LineageRegistry`, diversity, selection harness |
| **MNEMOSYNE** (`eidolith::mnemosyne`) | **Supported** | 6 bounded typed memory banks, privacy boundary, `MNM1` `v1→v2` migration, transactional restore, cross-platform atomic writes |
| **BIOSPHERE II** (`eidolith::biosphere_v2`) | **Supported (`4096²`) / Experimental (`8192²`)** | Sparse `TopDownElevation` hydrology/fire/lava/ice/regrowth, exact integer conservation, `BSP2` deltas, `SideViewBiosphereAdapter` |
| **SYNAPSE** (`eidolith::synapse`) | **Supported** | Read-only snapshots, `+4.7%` sampled telemetry, exact hash parity, LUMEN II overlays, `FlightRecorder`, JSON/CSV export |
| **NOOSPHERE C11/C++17 SDK** (`eidolith_noosphere_v1`) | **Supported (Win/Linux/Android)** | Opaque handles, two-call capacity queries, checkpoint restore, zero changes to `v0.4.0` ABIs |
| **LEVIATHAN Core** (`kinetics_v2`, `projectiles`, `combat`, `ecosystem`, `boss_engine`, `living_terrain`, `lumen_v2`) | **Supported (2D)** | Preserved & regression-tested (`eco_tiered_100` `12.1 µs`, `proj_storm_1000` `156.0 µs`, `living_terrain` `174.6 µs`) |
| **WorldForge I–VII, LUMEN, RESONANCE, Content Packs** | **Supported (2D)** | 35 staged passes, 32 `CosmoMatter`, `EHS1`/`EHS2`, ray-cast acoustics & WAV export, `ContentPackV1` |
| **Vulkan Compute & LUMEN II Shaders** | **Verified (RTX 4070 / lavapipe CI)** | Discrete GPU dispatch & software Vulkan sample |
| **UNIVERSALIS U1/U2/U3** (`eidolith-cosmogenesis-3d`) | **Prototype Only** | Excluded from default 2D Android runtime & SDK |
| **GPU Neural Inference** | **Not Implemented** | Deterministic CPU reference backend is authoritative |
| **Physical Pixel 10 Pro Fold** | **Unmeasured on v0.5.0** | Requires physical device attached for FPS & thermal profiling |

## Getting started

```sh
# Run all 7 NOOSPHERE quickstart examples (CORTEX, HYPERION, HEREDITAS, MNEMOSYNE, BIOSPHERE II, SYNAPSE)
cargo run --manifest-path engine/eidolith/Cargo.toml --release --example noosphere_quickstart_examples

# Run the 8-seed 5-cohort learning study (Untrained, Frozen, Random, Patrol, Adaptive Neural)
cargo run --manifest-path engine/eidolith/Cargo.toml --release --example noosphere_civilization_scenario

# Validate all 4 consumer workloads (DEMIURGE, NOEMA, VESPERWAKE, Tactical)
cargo run --manifest-path engine/eidolith/Cargo.toml --release --example noosphere_consumer_validation

# Run the expanded Grand Trials (N01-N08; pass --soak-secs 600 for the 10-minute sustained soak)
cargo run --manifest-path engine/eidolith/Cargo.toml --release --example noosphere_grand_trials -- --soak-secs 600

# Run LEVIATHAN regression benchmarks
cargo run --manifest-path engine/eidolith/Cargo.toml --release --example leviathan_benchmark_suite
```

### Minimal C11 integration (`eidolith_noosphere_v1.h`)

```c
#include "eidolith_noosphere_v1.h"

EidolithNoosphereConfigV1 cfg = {0};
cfg.abi_version = EIDOLITH_NOOSPHERE_ABI_VERSION;
cfg.struct_size = sizeof(cfg);
cfg.world_seed = 20261226ULL;
cfg.world_width = 256;
cfg.world_height = 256;
cfg.max_agents = 64;
cfg.max_resident_regions = 32;
cfg.max_dirty_bio_chunks = 16;

EidolithNoosphereHandle* h = eidolith_noosphere_create_v1(&cfg);
uint32_t idx = 0, gen = 0;
eidolith_noosphere_spawn_agent_v1(h, 1001ULL, 15, 10, 1, &idx, &gen);
eidolith_noosphere_step_v1(h);
eidolith_noosphere_destroy_v1(h);
```

Windows MSVC linking requires `ws2_32.lib userenv.lib ntdll.lib bcrypt.lib synchronization.lib`; Linux uses `-ldl -lpthread -lm`; Android NDK uses `-ldl -lm` with `-Wl,-z,max-page-size=16384`. See [SDK quick start](docs/sdk-quickstart.md) · [Migration guide](docs/noosphere/NOOSPHERE-COMPATIBILITY-AND-MIGRATION.md) · [Android host guide](android/README.md).

<img src="docs/brand/rift.svg" width="100%" alt="">

## Performance & evidence

All host measurements on **Windows 11 `x86_64`, Intel Core i9-14900HX (32 logical), 31.8 GiB RAM, NVIDIA RTX 4070 Laptop GPU** (`rustc 1.100.1 --release`):

### NOOSPHERE Grand Trials (N01–N08)

| Trial | Measurement | Result |
| --- | --- | ---: |
| **N01** | `32n` recurrent frozen (`10,000` / `20,000` agents) | p50 `20.3 ms` (`6.32 MB`) / p50 `39.4 ms` (`12.64 MB`, **`632 B/agent`**) |
| **N01** | `32n` active learning (`1,000` agents) · `512n` frozen (`250`) | p50 `8.0 ms` (`3.41 MiB`) · p50 `6.9 ms` (`1.11 MiB`) |
| **N02** | `HyperionExecutor` vs scoped `parallel.rs` (`16,384` items, `8t`) | **`295 µs` vs `1,308 µs` (`4.4×`)**, exact hash parity `b5406d5f7dd723ee` |
| **N03** | `HEREDITAS` 24-gen selection vs neutral control | selected `0.990` vs control `0.251` (`max_gen = 17`) |
| **N04** | `MNEMOSYNE` `10,000` agents + `20×` atomic cold reopen | `640 KB` encoded (`7.2 ms` enc / `14.5 ms` dec), `20/20` reopen `PASS` |
| **N05** | `BIOSPHERE II` `4096×4096` qualified / `8192×8192` stretch | `16.8M` / `67.1M` addr cells · `9,360 B` RAM · `8,799 B` delta · **`0` water drift** |
| **N06** | `SYNAPSE` overhead (`64` agents × `64` ticks, hash/16t) | **`+4.7%`**, exact disabled==enabled state hash parity |
| **N07** | Integrated `256` agents (`128` Full + `64` Reduced + `64` Dormant) | `9,472` decisions in `31.60 ms` (**`299,722 decisions/s`**) |
| **N08** | **`10-minute` (`600.00 s`) continuous 6-system soak** | `567,625` ticks · **`0 B` tracked mem growth** (`447,772 B`) · `max_dL1=23.638` · **`0` drift** |

### 5-Cohort Multi-Seed Learning Study (`8` seeds × `240` ticks × `32` agents)

| Cohort | Mean Net Energy | Mean Forage Harvested | Mean `dL1` |
| --- | ---: | ---: | ---: |
| `1_untrained_neural` / `2_frozen_neural` | `-6,416.2` | `74,049.5` | `0.000` |
| `3_random_legal` | `-3,335.6` | `265,249.5` | `0.000` |
| `4_deterministic_patrol` | `-7,375.0` | `35,900.0` | `0.000` |
| **`5_adaptive_neural`** | **`-1,516.9`** | **`319,224.0`** | **`5.844`** |

### Historical LEVIATHAN & WorldForge Verification

| Measurement | Result | Notes |
| --- | ---: | --- |
| **LEVIATHAN `eco_tiered_100` / `proj_storm_1000` / `living_terrain`** | `12.1 µs` / `156.0 µs` / `174.6 µs` | `v0.5.0` release regression suite (`parallel_determ bit_exact=true`) |
| **1,048,576** edits (cold reopen, 2 processes) | `1.75 s` write / `1.13 s` verify | `3.01 MiB` disk, `5.00 MiB` tracked peak, **`0` mismatches** (`v0.3.0`) |
| **10,000,000** edits (cold reopen, 2 processes) | `13.40 s` write / `5.71 s` verify | `20,195,988 B` disk, `10.00 MiB` tracked peak, **`0` mismatches** (`v0.3.0`) |
| **RTX 4070** Vulkan compute dispatch | `PASS` | `cosmo_render.comp.spv` (`9,920 B`), `sentinel255=(255,0,255)` |

> Engine-tracked memory counters exclude driver, JNI, and OS RSS allocations. During the 10-minute laptop soak, interval throughput settled `3,591 → 850 → 494` ticks/s with flat `447,772 B` tracked memory. Full disclosures and reproduction commands: [NOOSPHERE-BENCHMARKS.md](docs/noosphere/NOOSPHERE-BENCHMARKS.md) · [Changelog](CHANGELOG.md).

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
