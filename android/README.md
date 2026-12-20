# LUMEN on Android

The sample launches an Android `SurfaceView` and submits a generated tile scene
to the extracted C++ Vulkan renderer. It uses no Vesperwake assets, networking,
saves, signing material, or application resources. The JNI and Kotlin bridge
live under the independent `com.shamelessabyss.eidolith` package.

## Build

Use JDK 21, Gradle 8.11.1, Rust with rustup, Android SDK Platform 35, Build
Tools 35.0.0, NDK 27.2.12479018 and SDK CMake 3.22.1. The sample supports
arm64-v8a (default) and x86_64. From the repository root:

```sh
bash android/tools/build-rust-ffi.sh arm64-v8a
gradle -p android --no-daemon :sample:assembleDebug
```

For an x86_64 Vulkan Android emulator, substitute `x86_64` on the first line and
pass `-PeidolithAbi=x86_64` on the second. This builds a separate development
package, not a signed Vesperwake release. No production signing is configured.
The APK is in `android/sample/build/outputs/apk/debug/`.

On a Vulkan 1.1 capable device, launch **EIDOLITH Sample**, check that the
generated checker tiles are visible and the status says **Direct Vulkan**.
Tap the status button to request a native sound cue; long-press it to copy
renderer and SENTINEL JSON. Background, resume and rotate, then check that
presentation returns. These are instructions for device qualification, not
a claim that the independently packaged sample has already passed it.

## Compatibility boundary

The renderer uses a four-texture LUMEN pipeline and the original numeric
palette layout: 16 columns, 28 pixels per atlas cell with 2 pixels of padding,
240 tile IDs, and a compact per-cell light byte. This is a retained protocol
contract, not a dependency on the game atlas; the sample fills it procedurally.
Bindings 0–3 carry terrain, actor sprites, procedural UI glyphs, and optional
scenery. JNI retains the existing world and save adapter methods to keep the
source snapshot functional. The Android build selects the Rust
`vesperwake-adapter` feature to link those compatibility exports, but the
sample does not open a Vesperwake world.

The portable host tests cover swapchain lifecycle contracts, staging,
surface transforms and render budgeting. They do not exercise the Android
window system or AAudio driver. Run them separately:

```sh
cmake -S native -B build/native -DEIDOLITH_NATIVE_UBSAN=ON
cmake --build build/native
ctest --test-dir build/native --output-on-failure
```

GLSL and the captured SPIR-V headers are under `native/lumen/`; the Gradle build
uses the committed headers and does not require a shader compiler. Regenerate
them with `glslc -O --target-env=vulkan1.1` and embed the resulting little-endian
32-bit words when changing GLSL. Standalone diagnostics are distinct from
the separately maintained EIDOLITH-Diagnostics Android app.

The portable frame timing recorder is `StallFlightLog.kt`, with an original
deterministic fixture in `android/host-tests/`. It is provided for host
applications to feed their own callback timing. It does not synthesize data
or automatically upload any diagnostics.

```sh
kotlinc android/sample/src/main/kotlin/com/shamelessabyss/eidolith/StallFlightLog.kt \
  android/host-tests/StallFlightLogChecks.kt -include-runtime -d /tmp/eidolith-stalls.jar
java -jar /tmp/eidolith-stalls.jar
```
