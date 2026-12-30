# Operation Prometheus — Architecture & Simulation Audit

## 1. Honest Audit of `EIDOLITH v0.3.0 | INFINITUM` Source Tree

Before designing integrations, every referenced subsystem name was audited directly against `D:\eidolith-prometheus\engine\*\src` (`1d0e716`):

| Subsystem Name | Status in `v0.3.0` Source | Actual Location / Notes |
| --- | --- | --- |
| **GENESIS** | **Present & Verified** (36 hits) | `eidolith::genesis` (`ecology`, `sites`, `sky`, `stream`) |
| **WORLDFORGE / Cosmogenesis** | **Present & Verified** | `eidolith::worldforge` (`WorldPlan`, `CosmoMatter` 32 materials, `Alchemy`, `Biosphere`, `Geology`, `Physics`) |
| **OVERDRIVE** | **Present & Verified** | `eidolith::worldforge::overdrive` (`EcologySim`, `EcoPatch`, `AiActor`, `LightingField`, `view_cache`, `active_sim`, `flight_recorder`) |
| **LUMEN** | **Present & Verified** (21 hits) | `eidolith::lumen_atmosphere` (`BiomeAtmosphereWeights`, `AtmosphereBlender`, `MaterialAppearance`, `render_lit_cross_section_rgb`) |
| **RESONANCE** | **Present & Verified** (34 hits) | `eidolith::resonance`, `eidolith::resonance_acoustics` (`trace_acoustic_path`, `BusMixer`, `AudioEventDeduplicator`, `write_pcm16_wav`, `synthesize_ambience_bed`) |
| **KINETICS 2D** | **Present & Verified** (11 hits) | `eidolith::kinetic`, `eidolith::kinetic_bodies` (swept CCD, stack solver, `EK2D` codec, breakable links) |
| **AEGIS** | **Present & Verified** (26 hits) | `eidolith::aegis` |
| **SENTINEL / VELOCITY / VISIBILITY / CATACLYSM** | **Present & Verified** | `eidolith::{sentinel, velocity, visibility, cataclysm}` |
| **CONTENT_PACK** | **Present & Verified** | `eidolith::content_pack::ContentPackV1` |
| **HORIZON** | **Present & Verified** | `eidolith-horizon` (streaming, `cosmo_store`, persistence) |
| **UNIVERSALIS 3D** | **Prototype Only** | `eidolith-cosmogenesis-3d` (excluded from Android 2D runtime; `HAS_3D_SYMBOLS=0`) |
| **ENTROPY** | **No standalone module** (4 mentions) | Appears only as incidental text/comments |
| **ATLAS / NEXUS / ORACLE** | **No standalone module** (1–3 mentions) | Not implemented as separate subsystems in `v0.3.0` |
| **HEREDITAS** | **Absent** (0 hits) | Future target; Prometheus defines `MorphosGenome` ready for future crossover/inheritance |
| **CORTEX / MNEMOSYNE / CHRONOS** | **Absent** (0 hits) | Future targets; `AiActor` currently provides bounded short-term noise memory (`memory_ticks`) |

**Design Rule:** `eidolith-prometheus` never pretends absent modules exist. It couples directly to verified `v0.3.0` types:
- `eidolith::worldforge::overdrive::EcoPatch` → `FLORA::FloraEnv` (moisture, light, nutrients, biomass, dormancy)
- `eidolith::worldforge::cosmogenesis::materials::CosmoMatter` → `CHROMA::MaterialId` + `AcousticMaterialProps`
- `eidolith::lumen_atmosphere::{BiomeAtmosphereWeights, MaterialAppearance}` → `CHROMA` & `DEMO D` diorama lighting
- `eidolith::resonance_acoustics::{ACOUSTIC_SAMPLE_RATE, AcousticPath, BusMixer, trace_acoustic_path, write_pcm16_wav}` → `SONORA` (reused directly, zero duplication!)
- `eidolith::worldforge::cosmogenesis::plan::WorldPlan` & `LightingField` → `DEMO D` living diorama & `ARGUS` exploration probe

---

## 2. Crate Placement & Core Invariants

`engine/eidolith-prometheus` mirrors `engine/eidolith-cosmogenesis-3d`:
- **Package:** `eidolith-prometheus` (`0.1.0`, Apache-2.0, Rust 2021, MSRV 1.70+)
- **Safety:** `#![forbid(unsafe_code)]`
- **Dependencies:** `eidolith = { path = "../eidolith" }` and `std` ONLY — **zero external crates**
- **Android 2D ABI Impact:** **Zero.** `engine/eidolith`, `engine/eidolith-ffi` (`COSMO_V4_ABI_VERSION == 4`), and Android 2D builds (`HAS_3D_SYMBOLS=0`) remain completely untouched.

---

## 3. Three-Tier Execution Environment Architecture

| Tier | Environment | Primary Workloads | Budget / Design Constraint |
| --- | --- | --- | --- |
| **A. Development-Time** | Desktop (`i9-14900HX`, 32 GiB RAM, `RTX 4070` 8 GiB VRAM) | SDF raymarching experiments, Gray-Scott RD tuning, full multi-angle ICONOGRAPH bakes, Demo D diorama renders, ARGUS regression suites | Run examples with `--release`; keep individual demo bakes within seconds, no uncontrolled parallel builds |
| **B. Build-Time** | Deterministic CI / local release host | Reconstruct production sprite atlases, OBJ meshes, material tiles, manifests, WAV banks from `DAEDALUS` JSON specs + fixed seeds | 100% bit-exact SHA-256 parity across clean runs; zero external binary artwork dependencies |
| **C. Runtime** | Mobile target (`Pixel 10 Pro Fold`, GrapheneOS, 16 GiB RAM) & mainstream phones | Play pre-baked straight-alpha sprite atlases, contact-synced animation resampling, `Lumen` dynamic tinting, lightweight `Sonora` modal SFX / `Resonance` occlusion | Zero raymarching or Gray-Scott simulation on-device; physical mobile telemetry currently **`UNMEASURED`** |

---

## 4. Module Map (`engine/eidolith-prometheus/src/`)

- `math.rs` — SplitMix64 RNG, FNV-1a, pure-Rust SHA-256, `Vec2`/`Vec3`/`Mat3`/`Quat`, smooth CSG, 2D/3D gradient noise, fBM, domain warp, Worley cellular noise, sRGB↔linear & OKLab perceptual color space.
- `png.rs` — Deterministic pure-Rust RGBA8/RGB8 PNG encoder (stored DEFLATE blocks + Adler-32 + IEEE CRC-32) + crisp 5×7 bitmap label renderer.
- `morphos.rs` — Composable 3D SDF scene graph (`RoundedCone`, `Capsule`, `Ellipsoid`, `Torus`, `RoundBox`, `RadialRibs`, `TwistY`, `BendX`, `NoiseDisplace`), raymarcher, soft shadows, AO, surface-nets `.obj` isosurface exporter, and `MorphosGenome`.
- `chroma.rs` — 11 procedural PBR materials, deterministic 2D Gray-Scott reaction-diffusion solver, seamless map synthesis (albedo/normal/height/roughness/emission), and coupled `AcousticMaterialProps`.
- `flora.rs` — 4 parametric L-system + golden-angle phyllotaxis tree families (`CanopyOak`, `AlpineSpire`, `RiparianWillow`, `AbyssalMycelium`), `EcoPatch` coupling, age/stress variation, and SDF + OBJ emission.
- `anima.rs` — Hierarchical skeletons, analytical 2-bone IK, FABRIK chain solver, spring secondary motion, world-space foot pinning, flagship creature **`Mycelith`** (15-bone rig + 5 clips), socket anchors, and Atelier-compliant `contacts.json` export.
- `iconograph.rs` — World-texel-snapped orthographic 3D G-buffer renderer with majority-vote supersampling, OKLab palette quantization, material-aware Bayer 4×4 dithering, hue-shifted selective outlines ("sel-out"), orphan-pixel cleanup, glow-off toggle, and 2 px extruded-gutter sprite atlas packer.
- `sonora.rs` — 5-mode physical modal synthesis driven by `CHROMA`, `jsfxr`-style oscillator/filter SFX synth, dual-formant creature vocalization, and adaptive sanctuary soundscape built on `eidolith::resonance_acoustics`.
- `argus.rs` — Temporal pixel stability score, silhouette cohesion & orphan-pixel QA, world-space contact pin drift verifier, and autonomous `WorldPlan` + `LightingField` + `EcologySim` + `AiActor` verification probe.
- `daedalus.rs` — Human- and agent-readable deterministic JSON creator specs (`ForestSpec`, `CreatureSpec`, `DioramaSpec`) with generator version & SHA-256 input fingerprinting.
