# EIDOLITH v0.1.0 Developer SDK Quick Start

Build your first procedural world, stream chunks, render pixels, edit across region boundaries, save durably, and reopen from disk — with **zero dependency on the EIDOLITH repository source tree**.

## Included Packages

| Package | Target | Contents |
|---|---|---|
| `EIDOLITH-SDK-v0.1.0-Windows-x86_64.zip` | Windows x86_64 (MSVC) | `include/`, `lib/eidolith_ffi.lib` (with `horizon-v2`), C11 & C++17 examples, `CMakeLists.txt`, Vulkan shaders, `docs/` |
| `EIDOLITH-SDK-v0.1.0-Linux-x86_64.tar.gz` | Linux x86_64 (glibc / GCC 13+) | `include/`, `lib/libeidolith_ffi.a` (with `horizon-v2`), C11 & C++17 examples, `CMakeLists.txt`, Vulkan shaders, `docs/` |
| `EIDOLITH-SDK-v0.1.0-Android-arm64.zip` | Android `arm64-v8a` (API 26+) | `include/`, `lib/libeidolith_ffi.a` (with `horizon-v2`), JNI/Vulkan bridge example, 16 KiB CMake config, `docs/` |

## First World in C++17 (Independent Build)

Extract the SDK archive anywhere (e.g. `eidolith-sdk/`), then configure and build the included example:

```sh
cmake -S eidolith-sdk/examples/cpp17 -B build-cpp -DEIDOLITH_SDK_DIR="$PWD/eidolith-sdk"
cmake --build build-cpp --config Release
./build-cpp/horizon_cpp_client ./my_first_world_store
```

On Windows PowerShell (Developer Command Prompt / MSVC):

```powershell
cmake -S eidolith-sdk/examples/cpp17 -B build-cpp -G "Visual Studio 17 2022" -A x64 -DEIDOLITH_SDK_DIR="$PWD\eidolith-sdk"
cmake --build build-cpp --config Release
.\build-cpp\Release\horizon_cpp_client.exe .\my_first_world_store
```

Expected output: `HORIZON_V2_CPP17_STAGED_PASS` (opens a Titanic Continental world, streams a region boundary, cuts a 5-step Aetherstone stair across `x = -1..0`, checkpoints durably, closes, reopens cold opening `<= 3` files, and verifies every step).

## First World in C11

**Linux:**
```sh
cc -std=c11 -Wall -Wextra -Werror -Ieidolith-sdk/include \
  eidolith-sdk/examples/c11/horizon_v2.c \
  eidolith-sdk/lib/libeidolith_ffi.a -ldl -lpthread -lm -o horizon_c11
./horizon_c11 ./my_c_store
```

**Windows (MSVC):**
```bat
cl /std:c11 /W4 /WX /Ieidolith-sdk\include ^
  eidolith-sdk\examples\c11\horizon_v2.c ^
  eidolith-sdk\lib\eidolith_ffi.lib ^
  ws2_32.lib userenv.lib bcrypt.lib ntdll.lib synchronization.lib
horizon_v2.exe .\my_c_store
```

## Public C Headers

| Header | Purpose | Stability |
|---|---|---|
| `eidolith_horizon_v2.h` | Streaming runtime, paged edits, transactional checkpoints, leases, stats | Opt-in v2 (0.x evolving) |
| `eidolith_worldforge_v1.h` | Single-session Classic/Continental world, palette projection, `EWFG` save | Stable v1 baseline |
| `eidolith_frame_v1.h` | Bounded frame packet (`EDL1` → `EDF1`) renderer transport | Stable v1 baseline |
| `eidolith_engine_v2.h` | GPU tile instance transport & parity fixture | v2 |
| `eidolith_runtime_v2.h` | Split-ownership runtime bridge | v2 |

## Android Integration (`arm64-v8a`, 16 KiB Page Size)

1. Link `lib/libeidolith_ffi.a` from `EIDOLITH-SDK-v0.1.0-Android-arm64.zip` in your CMake build:
   ```cmake
   add_library(my_game_native SHARED jni_bridge.cpp)
   target_include_directories(my_game_native PRIVATE "${EIDOLITH_SDK_DIR}/include")
   target_link_options(my_game_native PRIVATE "-Wl,-z,max-page-size=16384")
   target_link_libraries(my_game_native PRIVATE "${EIDOLITH_SDK_DIR}/lib/libeidolith_ffi.a" vulkan android log dl m)
   ```
2. Keep all `eidolith_horizon_v2_*` calls on one owner thread (never the Android UI thread).
3. On Android foldables, match `VkSurfaceCapabilitiesKHR::currentTransform` natively for `preTransform` (or avoid unconditional swapchain recreation on `VK_SUBOPTIMAL_KHR`).

## ABI & Version Compatibility

- Engine version: `0.1.0` (`EIDOLITH v0.1.0 — THE LONG HORIZON`)
- `eidolith_horizon_v2`: `EIDOLITH_HORIZON_V2_ABI_VERSION == 2`; every descriptor carries `struct_size` + `abi_version`.
- `eidolith_worldforge_v1`: unchanged (`MAX_EDITS = 262,144`, `EWFG` format unchanged).
- Rust crates (`engine/eidolith`, `engine/eidolith-horizon`, `engine/eidolith-ffi`): Rust 2021 edition, `rust-version = "1.70"`, **zero external crate dependencies**.
