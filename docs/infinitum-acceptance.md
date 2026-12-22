# EIDOLITH v0.3.0 | INFINITUM — Acceptance & Qualification Ledger

Durable qualification record for **EIDOLITH `v0.3.0 | INFINITUM`**, built on immutable **`v0.2.0 | CONVERGENCE`** (`1dcdc62d808938aa429d453cd1d4b36cd4bb6d06`).

## Environment

| Item | Value |
| --- | --- |
| Build host | Windows 11 Home (26H2) `x86_64`, Intel Core i9-14900HX (32 logical CPUs), 31.78 GiB RAM |
| Discrete GPU | NVIDIA GeForce RTX 4070 Laptop GPU (Vulkan `1.4.351`) |
| Compilers & Tooling | Rust `1.100.x` (MSVC + `aarch64-linux-android` + WSL Linux `x86_64`), MSVC 2022, GCC/G++ (WSL Ubuntu), NDK `27.2.12479018`, CMake `3.22.1`, Gradle `9.3.1`, JDK 21 |
| Engine semver | `0.3.0` (unified across `VERSION`, `eidolith`, `eidolith-horizon`, `eidolith-ffi`, `eidolith-cosmogenesis-3d`) |
| ABI / Store versions | `WorldForgeV1` (v1), `Horizon v2` / `EHS1` (v2/v1), `cosmogenesis-v4` / `EHS2` (v4/v2, additive `eidolith_cosmo_v4_trace_acoustics`), `EK2D` (v1), `EU3D` (v1), `ContentPackV1` (v1) |
| Android app version | `com.shamelessabyss.eidolith.horizonlab` (`versionCode = 6`, `versionName = "0.3.0-infinitum"`) |

## Honest Status Legend

- **`VERIFIED_HOST`**: Compiled and executed cleanly on Windows `x86_64` and/or WSL Linux `x86_64`.
- **`VERIFIED_GPU`**: Dispatched and read back on discrete GPU (`NVIDIA GeForce RTX 4070 Laptop GPU`, Vulkan `1.4.351`).
- **`EXPERIMENTAL_INTEGRATED`**: Wired into optional/additive runtime API (`cosmogenesis-v4`, `lumen_atmosphere`, `resonance_acoustics`, `kinetic_bodies`, `infinitum_expedition`).
- **`PROTOTYPE_ONLY`**: Standalone research crate (`eidolith-cosmogenesis-3d`); excluded from 2D Android builds.
- **`UNMEASURED`**: Not executed in this session (requires physical hardware or extended runtime window).
- **`BLOCKED_EXTERNAL`**: Requires external credential/device absent from this build host.

## New Operation Infinitum Subsystems (`v0.3.0`)

| Subsystem | Implementation & Evidence | Status |
| --- | --- | --- |
| **WorldForge — Seamless Deep Furnace** | `pipeline.rs` seeded `DOMAIN_THERMAL` ceiling wave eliminates flat `y = 3/4 * height` stripe; visually verified in `docs/assets/cosmogenesis-seed-gallery.png`; `cosmogenesis_core` + `cosmogenesis_qualification` pass | **`VERIFIED_HOST`** |
| **LUMEN 2D Atmosphere & Shading** | `lumen_atmosphere.rs` (continuous 5-regime biome weights, hysteresis `AtmosphereBlender` vs instant-snap control, 32-material appearance, `render_lit_cross_section_rgb()`); `tests/lumen_atmosphere.rs`; `docs/assets/infinitum-lumen-lit-world.png` | **`VERIFIED_HOST`** |
| **RESONANCE Acoustics, Bus Mixer & WAV Lab** | `resonance_acoustics.rs` (Bresenham terrain occlusion, 8-ray cavern enclosure reverb, soft `tanh` limiter `\|s\| <= 1.0`, 6-bus `BusMixer`, `AudioEventDeduplicator`, `synthesize_ambience_bed()`, PCM16 WAV encoder); `tests/resonance_acoustics.rs`; 3 WAVs via `resonance_lab_wav` (`open_rms=0.0391`, `occ_rms=0.0092`, `cav_rms=0.0373`) | **`VERIFIED_HOST`** |
| **KINETICS 2D Rigid-Body Spine** | `kinetic_bodies.rs` (`Shape2D::Aabb`/`Circle`, swept anti-tunneling CCD, restitution/friction, buoyancy/drag, 4-pass vertical stack, `BreakableLink`, `raycast_tiles()`, deduplicated `TriggerTracker`, `wake_bodies_near_edit()`, `EK2D` v1 codec, Resonance event hook); `tests/kinetic_bodies.rs` | **`VERIFIED_HOST`** |
| **Coupled End-to-End Expedition** | `infinitum_expedition.rs` (`INFINITUM_EXPEDITION_DEMO_PASS seed=20261220 parity=true drained=true fractured=true`); `tests/infinitum_expedition.rs`; `docs/assets/infinitum-expedition-before-after.png`; `infinitum_expedition_audio.wav` (`230,444 B`) | **`EXPERIMENTAL_INTEGRATED`** |
| **Creator Content Packs (`ContentPackV1`)** | `content_pack.rs` (strict validation, FNV-1a digest, two distinct game rulesets running on unchanged core); `tests/content_pack.rs` | **`VERIFIED_HOST`** |
| **Additive C ABI Terrain Acoustics** | `eidolith_cosmo_v4_trace_acoustics()` preserving `COSMO_V4_ABI_VERSION == 4`; verified live wall excavation in `cosmogenesis_v4.c` | **`VERIFIED_HOST`** |
| **UNIVERSALIS U1/U2/U3 3D Prototype** | `eidolith-cosmogenesis-3d` (6-face neighbor-culled `BrickMesh` + naive seam negative control, `EU3D` v1 codec, multi-material voxel field, multi-LOD, 3D raycast, swept `RigidBody3D`, `CubeFace` cube-sphere coordinates, `rebase_sector_offset()`); `universalis_3d_lab` (`bricks=2 edits=8192 triangles=2048 size=784x200`); `docs/assets/universalis-3d-lab-render.png` | **`PROTOTYPE_ONLY`** |

## Full `v0.3.0` Qualification Matrix

| Gate | Platform / Tool | Measured Result | Status |
| --- | --- | --- | --- |
| Rust test suite (all 4 crates) | Windows `x86_64`, `--locked --offline --release` | `eidolith` (default + `vesperwake-adapter`), `eidolith-horizon`, `eidolith-ffi` (default, `vesperwake-adapter`, `horizon-v2,cosmogenesis-v4`), `eidolith-cosmogenesis-3d` (3/3) — **all PASS** | **`VERIFIED_HOST`** |
| Strict Clippy (`-D warnings`) | `eidolith-ffi`, `eidolith-horizon`, `eidolith-cosmogenesis-3d` | **0 warnings, 0 errors** (MSRV `1.70.0` preserved) | **`VERIFIED_HOST`** |
| `cosmogenesis_survey` | Windows `x86_64` release | `12 worlds (1.06 ms)`, `64/64 holdout (max 3,288 B, 5.14 ms)`, 4 fresh seamless-furnace PPMs | **`VERIFIED_HOST`** |
| `overdrive_10k_survey` | Windows `x86_64` release | `10,000/10,000` bounded, `max=12,752 B`, `left=5,022 / right=4,969`, `forced_side_control_caught=true`, `496.1 ms` | **`VERIFIED_HOST`** |
| **1,048,576** edits cold-process verify | `million_edit_verify` (2 OS processes) | Write `1,748.91 ms` (`3,158,517 B`, `peak_mem=5,243,392 B`); Verify `startup_files=3`, `verified=1,048,576`, `mismatches=0`, `neighbor_mismatches=0`, `1,132.67 ms` | **`VERIFIED_HOST`** |
| **10,000,000** edits cold-process verify | `verify_10m_overdrive` (2 OS processes) | Write `13,398.45 ms` (`20,195,988 B`, `peak_mem=10,486,272 B`); Verify `startup_files=3`, `verified=10,000,000`, `mismatches=0`, `sentinel_ok=true`, `5,707.36 ms` | **`VERIFIED_HOST`** |
| C11 ABI (incl. live acoustics) & C++17 | MSVC 2022 (`/W4 /WX` C11, `/W4` C++17) | `COSMOGENESIS_C11_ABI_PASS`, `COSMOGENESIS_PROBE_CPP17_PASS`, `ROTATION_STORM_LIFETIME_PASS (subopt_accepted=10000 recreations=1 switches=200 reads=1646)`, `SECOND_CLIENT_DETACHED_PASS` | **`VERIFIED_HOST`** |
| Discrete GPU Vulkan compute readback | RTX 4070 Laptop GPU (Vulkan `1.4.351`) | Fresh `cosmo_render.comp.spv` (`9,920 B`, `glslc -O`): `sentinel255=1 (255,0,255) lava=1 shell=1 corrosive=1 cursor=1` (`DESKTOP_VULKAN_COMPUTE_DISPATCH_PASS`) | **`VERIFIED_GPU`** |
| Android `arm64-v8a` & unsigned `vc6` APK | NDK `27.2.12479018`, Gradle `9.3.1` | `libeidolith_ffi.a` (`27,730,244 B`), unsigned APK (`3,080,398 B`), `zipalign -c -P 16` **Verification successful**, all 3 ELF `LOAD` segments aligned to `0x4000`, `JNI_EXPORT_COUNT=23`, **`HAS_3D_SYMBOLS=0`** | **`VERIFIED_HOST`** (unsigned) |
| WSL Linux contracts, host checks & SDK | WSL Ubuntu (GCC/G++ UBSan) | `check-contracts.sh` (5/5 UBSan PASS), `check-worldforge-host.sh` (`WORLDFORGE_C_HOST_PASS`), `libeidolith_ffi.a` (`26,702,932 B`), clean-room `COSMOGENESIS_C11_ABI_PASS` (incl. acoustics), `HORIZON_V2_C11_PASS`, `COSMOGENESIS_PROBE_CPP17_PASS` | **`VERIFIED_HOST`** |
| Horizon Lab `v0.3.0` QA APK signing | `eidolith-horizon-lab-qa.jks` (`5c7ef440...`) | Keystore password not configured on build host | **`BLOCKED_EXTERNAL`** |
| Physical Pixel 10 Pro Fold (GrapheneOS) | Touch-only route (`docs/first-phone-run.md`) | Requires owner device | **`UNMEASURED`** |
| 2-hour endurance soak / live audio device | Host / physical hardware | Offline WAV synthesis verified; live hardware output device & 2-hr soak not executed in this session | **`UNMEASURED`** |

## Explicit Known Limitations

1. In `infinitum-lumen-lit-world.png`, the two demo point emitters sit inside solid rock tiles so only limited light leaks into neighboring tiles; placing dynamic lights inside open caverns illuminates much larger volumes.
2. `universalis_3d_lab` uses a CPU software perspective rasterizer (not yet a real-time Vulkan 3D swapchain client — Milestone U2 real-time Vulkan window remains future work).
3. `resonance_acoustics` produces verified offline 48 kHz stereo PCM WAVs and deterministic DSP tests; OS-level live AAudio/Oboe/WASAPI device playback callbacks are not yet integrated.
4. Tracked memory counters (`5.00 MiB` / `10.00 MiB`) cover `BudgetLedger` allocations, not OS RSS/PSS.
