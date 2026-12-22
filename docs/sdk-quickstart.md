# EIDOLITH v0.2.0 Developer SDK Quick Start

Build your first procedural world, stream chunks, render pixels, edit across region boundaries, save durably, and reopen from disk — with **zero dependency on the EIDOLITH repository source tree**.

## Included Packages

| Package | Target | Contents |
| --- | --- | --- |
| `EIDOLITH-SDK-v0.2.0-Windows-x86_64.zip` | Windows x86_64 (MSVC) | `include/`, `lib/eidolith_ffi.lib` (`horizon-v2` + `cosmogenesis-v4`), C11 & C++17 examples, `CMakeLists.txt`, Vulkan shaders, `docs/` |
| `EIDOLITH-SDK-v0.2.0-Linux-x86_64.tar.gz` | Linux x86_64 (glibc / GCC 13+) | `include/`, `lib/libeidolith_ffi.a` (`horizon-v2` + `cosmogenesis-v4`), C11 & C++17 examples, `CMakeLists.txt`, Vulkan shaders, `docs/` |
| `EIDOLITH-SDK-v0.2.0-Android-arm64.zip` | Android `arm64-v8a` (API 26+) | `include/`, `lib/libeidolith_ffi.a` (`horizon-v2` + `cosmogenesis-v4`), 16 KiB alignment guidance, `docs/` |

## First Cosmogenesis World in C11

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

## First Cosmogenesis Probe in C++17

**Linux:**
```sh
c++ -std=c++17 -Wall -Wextra -O2 -Ieidolith-sdk/include \
  eidolith-sdk/examples/cpp17/main.cpp \
  eidolith-sdk/lib/libeidolith_ffi.a -ldl -lpthread -lm -o cosmo_cpp17
./cosmo_cpp17 ./my_cosmo_store
```

**Windows (MSVC):**
```bat
cl /std:c++17 /EHsc /W4 /O2 /Ieidolith-sdk\include ^
  eidolith-sdk\examples\cpp17\main.cpp ^
  eidolith-sdk\lib\eidolith_ffi.lib ^
  ws2_32.lib userenv.lib bcrypt.lib ntdll.lib synchronization.lib
main.exe .\my_cosmo_store
```

## Public C & C++ Headers

| Header | Purpose | Stability |
| --- | --- | --- |
| `eidolith_cosmogenesis_v4.h` | Opt-in Cosmogenesis `WorldPlan`, 32-material sampling, `AlchemySolver`, `EHS2` save/load, pass digests, backed by `RevisionedViewCache` + `FlightRecorder` | Opt-in v4 (`--features cosmogenesis-v4`) |
| `eidolith_cosmogenesis.hpp` | C++17 RAII wrapper over `eidolith_cosmogenesis_v4.h` | Opt-in v4 |
| `eidolith_horizon_v2.h` | Streaming runtime, paged edits, transactional checkpoints, leases, stats (`EHS1`) | Opt-in v2 (`--features horizon-v2`) |
| `eidolith_worldforge_v1.h` | Single-session Classic/Continental world, palette projection, `EWFG` save | Stable v1 baseline |
| `eidolith_frame_v1.h` | Bounded frame packet (`EDL1` → `EDF1`) renderer transport | Stable v1 baseline |
| `eidolith_engine_v2.h` | GPU tile instance transport & parity fixture | v2 |
| `eidolith_runtime_v2.h` | Split-ownership runtime bridge | v2 |

## Android Integration (`arm64-v8a`, 16 KiB Page Size)

1. Link `lib/libeidolith_ffi.a` from `EIDOLITH-SDK-v0.2.0-Android-arm64.zip` in your CMake build:
   ```cmake
   add_library(my_game_native SHARED jni_bridge.cpp)
   target_include_directories(my_game_native PRIVATE "${EIDOLITH_SDK_DIR}/include")
   target_link_options(my_game_native PRIVATE "-Wl,-z,max-page-size=16384")
   target_link_libraries(my_game_native PRIVATE "${EIDOLITH_SDK_DIR}/lib/libeidolith_ffi.a" vulkan android log dl m)
   ```
2. Keep all `eidolith_horizon_v2_*` and `eidolith_cosmo_v4_*` calls on one owner thread (never the Android UI thread).
3. On Android foldables, match `VkSurfaceCapabilitiesKHR::currentTransform` natively for `preTransform` and guard against unconditional swapchain recreation on `VK_SUBOPTIMAL_KHR`.
4. The isolated 3D research crate (`eidolith-cosmogenesis-3d`) is **not** linked into the Android 2D runtime or SDK.

## Version & Compatibility Matrix

- Engine version: `0.2.0` (`EIDOLITH v0.2.0 | CONVERGENCE`)
- `eidolith_cosmogenesis_v4`: `COSMO_V4_ABI_VERSION == 4`, `EHS2` atomic store version `2`
- `eidolith_horizon_v2`: `EIDOLITH_HORIZON_V2_ABI_VERSION == 2`, `EHS1` immutable store version `1`
- `eidolith_worldforge_v1`: unchanged (`MAX_EDITS = 262,144`, `EWFG` format unchanged)
- Horizon Lab Android app: `versionCode = 5`, `versionName = "0.2.0-convergence"` (note: QA APK signing is currently `BLOCKED_EXTERNAL` pending host keystore password configuration)
- Rust crates (`engine/eidolith`, `engine/eidolith-horizon`, `engine/eidolith-ffi`, `engine/eidolith-cosmogenesis-3d`): Rust 2021 edition, `rust-version = "1.70"`, **zero external crate dependencies**.
