# EIDOLITH v0.3.0 Developer SDK Quick Start

Build deterministic procedural worlds, stream regions, simulate interacting matter and rigid bodies, trace terrain-occluded acoustics, save durably, and reopen cold — with **zero dependency on the EIDOLITH repository source tree**.

## Included Packages

| Package | Target | Contents |
| --- | --- | --- |
| `EIDOLITH-SDK-v0.3.0-Windows-x86_64.zip` | Windows x86_64 (MSVC) | `include/`, `lib/eidolith_ffi.lib` (`horizon-v2` + `cosmogenesis-v4`), C11 & C++17 examples, `cosmo_render.comp.spv`, `docs/` |
| `EIDOLITH-SDK-v0.3.0-Linux-x86_64.tar.gz` | Linux x86_64 (glibc / GCC 13+) | `include/`, `lib/libeidolith_ffi.a` (`horizon-v2` + `cosmogenesis-v4`), C11 & C++17 examples, `cosmo_render.comp.spv`, `docs/` |
| `EIDOLITH-SDK-v0.3.0-Android-arm64.zip` | Android `arm64-v8a` (API 26+) | `include/`, `lib/libeidolith_ffi.a` (`horizon-v2` + `cosmogenesis-v4`), 16 KiB guidance, `docs/` (zero 3D symbols) |
| `EIDOLITH-Audio-Lab-v0.3.0.zip` | Cross-platform audio | 4 playable 48 kHz 16-bit stereo PCM `.wav` renders synthesized directly by `resonance_acoustics` |

## First Cosmogenesis World + Live Terrain Acoustics in C11

**Linux:**
```sh
cc -std=c11 -Wall -Wextra -Werror -O2 -Ieidolith-sdk/include \
  eidolith-sdk/examples/c11/cosmogenesis_v4.c \
  eidolith-sdk/lib/libeidolith_ffi.a -ldl -lpthread -lm -o cosmo_c11
./cosmo_c11
```

**Windows (MSVC):**
```bat
cl /std:c11 /W4 /WX /O2 /Ieidolith-sdk\include ^
  eidolith-sdk\examples\c11\cosmogenesis_v4.c ^
  eidolith-sdk\lib\eidolith_ffi.lib ^
  ws2_32.lib userenv.lib bcrypt.lib ntdll.lib synchronization.lib
cosmogenesis_v4.exe
```

## Public C & C++ Headers

| Header | Purpose | Stability |
| --- | --- | --- |
| `eidolith_cosmogenesis_v4.h` | `WorldPlan`, 32-material sampling, `AlchemySolver`, `EHS2` save/load, pass digests, `RevisionedViewCache` + `FlightRecorder`, and **additive `eidolith_cosmo_v4_trace_acoustics()`** | Opt-in v4 (`--features cosmogenesis-v4`) |
| `eidolith_cosmogenesis.hpp` | C++17 RAII wrapper over `eidolith_cosmogenesis_v4.h` | Opt-in v4 |
| `eidolith_horizon_v2.h` | Streaming runtime, paged edits, transactional checkpoints, leases, stats (`EHS1`) | Opt-in v2 (`--features horizon-v2`) |
| `eidolith_worldforge_v1.h` | Single-session Classic/Continental world, palette projection, `EWFG` save | Stable v1 baseline |
| `eidolith_frame_v1.h` | Bounded frame packet (`EDL1` → `EDF1`) renderer transport | Stable v1 baseline |
| `eidolith_engine_v2.h` | GPU tile instance transport & parity fixture | v2 |
| `eidolith_runtime_v2.h` | Split-ownership runtime bridge | v2 |

## Rust Core New Modules in `v0.3.0` (`engine/eidolith`, zero external deps)

- `eidolith::lumen_atmosphere` — continuous biome weights, hysteresis `AtmosphereBlender`, 32-material appearance, `render_lit_cross_section_rgb()`
- `eidolith::resonance_acoustics` — terrain ray-cast occlusion, cavern reverb, `BusMixer`, `AudioEventDeduplicator`, ambience beds, PCM16 WAV export
- `eidolith::kinetic_bodies` — swept-CCD `RigidBody2D`, `BreakableLink`, `raycast_tiles()`, `TriggerTracker`, `EK2D` v1 codec
- `eidolith::content_pack` — validated `ContentPackV1` game rulesets & palette overrides
- `eidolith::infinitum_expedition` — coupled natural-site expedition uniting WorldForge, Alchemy, incremental Lighting, Kinetics, Biosphere, AI, and Resonance

## Version & Compatibility Matrix

- Engine version: `0.3.0` (`EIDOLITH v0.3.0 | INFINITUM`)
- `eidolith_cosmogenesis_v4`: `COSMO_V4_ABI_VERSION == 4` (additive acoustics function only), `EHS2` store version `2`
- `eidolith_horizon_v2`: `EIDOLITH_HORIZON_V2_ABI_VERSION == 2`, `EHS1` immutable store version `1`
- `eidolith_worldforge_v1`: unchanged (`MAX_EDITS = 262,144`, `EWFG` format unchanged)
- Horizon Lab Android app: `versionCode = 6`, `versionName = "0.3.0-infinitum"` (`BLOCKED_EXTERNAL` for QA signing; unsigned APK verified for 16 KiB ZIP/ELF alignment)
- `eidolith-cosmogenesis-3d` (Universalis U1/U2/U3): standalone optional crate, excluded from Android 2D runtime & SDK.
