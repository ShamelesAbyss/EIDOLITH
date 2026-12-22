# EIDOLITH v0.3.0 | INFINITUM

**Operation Infinitum** milestone release built on immutable [`v0.2.0 | CONVERGENCE`](https://github.com/ShamelesAbyss/EIDOLITH/releases/tag/v0.2.0) (`1dcdc62`) — adding **Lumen** atmosphere & material shading, **Resonance** terrain acoustics & WAV audio lab, **Kinetics 2D** rigid-body spine, a **coupled end-to-end expedition** on real generated `WorldPlan` terrain, **Creator Content Packs**, additive C ABI acoustics tracing, and **Universalis U1/U2/U3** 3D volumetric meshing, multi-LOD, swept 3D collision & cube-sphere coordinates.

> **Scope honesty:** Production engine scope remains **2D deterministic generation, streaming, simulation, physics, acoustics, persistence, and native SDKs** (zero external Rust crate dependencies, `#![forbid(unsafe_code)]` in `eidolith`). `eidolith-cosmogenesis-3d` (Universalis U1/U2/U3) is a standalone **`PROTOTYPE_ONLY`** crate excluded from the Android 2D runtime (`HAS_3D_SYMBOLS=0`).

## What's New Since v0.2.0

- **Seamless Deep Furnace (`WorldForge`):** Replaced the flat `y = 3/4 * height` transition with a seeded `DOMAIN_THERMAL` wave across all seeds.
- **LUMEN Atmosphere & Shading (`eidolith::lumen_atmosphere`):** Continuous 5-regime biome weights, temporal hysteresis `AtmosphereBlender` (prevents single-tile sky snapping), 32-material appearance table, and `render_lit_cross_section_rgb()` driven by incremental `LightingField`.
- **RESONANCE Acoustics, Bus Mixer & WAV Lab (`eidolith::resonance_acoustics`):** Bresenham terrain occlusion, 8-ray cavern enclosure reverb, soft `tanh` headroom limiter (`|s| <= 1.0`), 6-bus `BusMixer`, `AudioEventDeduplicator`, ambient beds, and 4 playable 48 kHz stereo PCM `.wav` renders bundled in **`EIDOLITH-Audio-Lab-v0.3.0.zip`**.
- **KINETICS 2D Rigid-Body Spine (`eidolith::kinetic_bodies`):** `Aabb`/`Circle`, sub-stepped swept CCD anti-tunneling, restitution/friction, buoyancy/drag, 4-pass vertical stack solver, `BreakableLink` fractures, `raycast_tiles()`, deduplicated `TriggerTracker`, `wake_bodies_near_edit()`, `EK2D` v1 mid-flight save/reopen codec, and direct `KineticContactEvent::to_impact_trigger()` feeding Resonance.
- **Coupled Expedition (`eidolith::infinitum_expedition`):** Discovers a natural perched-reservoir `WorldPlan` site and couples Alchemy, incremental Lighting (bit-parity vs `rebuild_reference()`), Kinetics 2D breakable span collapse, Biosphere ecology, AI flee response, and Resonance stereo audio mix vs an untouched sibling control.
- **Creator Content Packs (`eidolith::content_pack`):** Validated `ContentPackV1` with deterministic FNV-1a digest and two distinct game rulesets running on the unchanged core.
- **Additive C ABI (`cosmogenesis-v4`):** `eidolith_cosmo_v4_trace_acoustics()` tested via C11 wall excavation while keeping `COSMO_V4_ABI_VERSION == 4` binary-compatible.
- **UNIVERSALIS U1/U2/U3 (`eidolith-cosmogenesis-3d` — `PROTOTYPE_ONLY`):** Complete 6-face neighbor-culled `BrickMesh` + naive seam negative control, `EU3D` v1 codec, multi-material voxel sampling, multi-LOD (`1/2/4`), `raycast_voxels_3d()`, swept `RigidBody3D`, `CubeFace` cube-sphere unit directions, `rebase_sector_offset()`, and `universalis_3d_lab` 3-panel triptych render (lit / normal / depth).

## Measured Results (`v0.3.0`, Windows 11 `x86_64`, i9-14900HX, RTX 4070 Laptop GPU)

| Check | Exact Result | Scope |
| --- | --- | --- |
| **1,048,576** edits cold-process verify | Write `1,748.91 ms` (`3,158,517 B`, `peak_mem=5.00 MiB`); Verify `startup_files=3`, `verified=1,048,576`, `mismatches=0`, `neighbor_mismatches=0`, `1,132.67 ms` | Host (2 OS processes; tracked bytes) |
| **10,000,000** edits cold-process verify | Write `13,398.45 ms` (`20,195,988 B`, `peak_mem=10.00 MiB`); Verify `startup_files=3`, `verified=10,000,000`, `mismatches=0`, `sentinel_ok=true`, `5,707.36 ms` | Host (2 OS processes; tracked bytes) |
| **10,000-seed** descriptor survey | `10,000/10,000` bounded, `max=12,752 B`, `left=5,022 / right=4,969`, `forced_side_control_caught=true`, `496.1 ms` | Host (plan-level) |
| **Resonance Audio Lab (WAV)** | `open_rms=0.0391 (encl=0.35)`, `occ_rms=0.0092 (tiles=4)`, `cav_rms=0.0373 (encl=0.82)` | Offline 48 kHz stereo PCM synthesis |
| **Coupled Infinitum Expedition** | `seed=20261220 parity=true drained=true fractured=true` | Host end-to-end vs untouched control |
| **Universalis 3D Lab** | `bricks=2 edits=8192 triangles=2048 size=784x200` | CPU software triptych rasterizer (`PROTOTYPE_ONLY`) |
| **RTX 4070 Vulkan compute readback** | `cosmo_render.comp.spv` (`9,920 B`, `glslc -O`): `sentinel255=1 (255,0,255) lava=1 shell=1 corrosive=1 cursor=1` | Discrete GPU compute readback |
| **C11 / C++17 / Rotation** | `COSMOGENESIS_C11_ABI_PASS` (incl. acoustics), `COSMOGENESIS_PROBE_CPP17_PASS`, `ROTATION_STORM_LIFETIME_PASS`, `SECOND_CLIENT_DETACHED_PASS` | Host MSVC `/W4 /WX` & `/W4` |
| **Android `arm64-v8a` unsigned APK (`vc6`)** | `3,080,398 B`, `zipalign -c -P 16` OK, all 3 ELF `LOAD` aligned to `0x4000`, `JNI_EXPORT_COUNT=23`, `HAS_3D_SYMBOLS=0` | Cross-compile & alignment check (signing `BLOCKED_EXTERNAL`) |
| **WSL Linux `x86_64` clean-room SDK & UBSan** | 5/5 `check-contracts.sh`, `WORLDFORGE_C_HOST_PASS`, `COSMOGENESIS_C11_ABI_PASS` (incl. acoustics), `HORIZON_V2_C11_PASS`, `COSMOGENESIS_PROBE_CPP17_PASS` | WSL Ubuntu GCC/G++ (`-fsanitize=undefined`) |

## Downloads & Artifacts

- **Native SDKs:** `EIDOLITH-SDK-v0.3.0-Windows-x86_64.zip`, `EIDOLITH-SDK-v0.3.0-Linux-x86_64.tar.gz`, `EIDOLITH-SDK-v0.3.0-Android-arm64.zip`
- **Audio Lab (hear it!):** `EIDOLITH-Audio-Lab-v0.3.0.zip` (4 playable 48 kHz stereo PCM `.wav` files)
- **Audit Archives:** `EIDOLITH-Engine-v0.3.0-Source.zip`, `EIDOLITH-Documentation-v0.3.0.zip`, `EIDOLITH-Benchmark-Results-v0.3.0.zip`, `RELEASE-MANIFEST-v0.3.0.json`, `SHA256SUMS`

## Known Issues & External Gates

- **Horizon Lab `v0.3.0` (`versionCode = 6`) QA signing:** `BLOCKED_EXTERNAL` (keystore password absent on host). No unsigned or mismatched-key APK is published as signed; latest signed public APK remains [`v0.1.0-long-horizon`](https://github.com/ShamelesAbyss/EIDOLITH/releases/tag/v0.1.0-long-horizon).
- **Physical Pixel 10 Pro Fold (GrapheneOS):** `UNMEASURED` on `v0.3.0` (touch-only owner device check required).
- **Live audio output backends & real-time Vulkan 3D window:** Offline WAV synthesis and CPU 3D triptych rasterization are verified; live AAudio/Oboe/WASAPI callbacks and interactive Vulkan 3D swapchain remain future milestones.
