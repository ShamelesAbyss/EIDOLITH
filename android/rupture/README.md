# EIDOLITH Rupture

**Rupture** is a small, offline Android field lab for the INFINITUM engine. It installs as **EIDOLITH Rupture** (`com.shamelessabyss.eidolith.rupture`) beside the retired Horizon Lab demo. It neither reads nor migrates the old app's worlds.

1. **Survey** the default seed, type a different seed, or tap **Random**. The engine searches up to 64 seeds for a naturally generated perched reservoir with a buried hall and reports the actual seed.
2. Tap the orange marker or **Breach**. Watch engine-derived water cells, a simulated test span, lighting and a grazer's response. Use **Overview** for the wider cross-section.
3. Run **Control** on the same site without cutting the bank. **Reset** returns to the surveyed site. The display samples the underlying solver steps and plays them back more slowly so they are visible.
4. **Sound** plays the actual 48 kHz stereo RESONANCE mix generated for that run. It can be muted without changing the simulation.

WorldForge terrain, Alchemy cell state, Lumen colors and lighting parity, Kinetics body positions/fracture, and the grazer's AI decision are computed natively. Android draws the engine snapshots and instrumentation in a 2D view; this is not a Vulkan renderer benchmark or a persistent sandbox. Results can differ by seed. The span and creature are test actors placed at the discovered site. NPC behavior is shown as the scenario's sampled response, not a population simulation. No network or storage permissions are needed.

## Build

Use Android SDK 35, NDK 27.2.12479018, CMake 3.22.1, Gradle 8.11.1, JDK 17 or 21, and a Rust toolchain with the `aarch64-linux-android` target:

```sh
cargo test --locked --manifest-path engine/eidolith-rupture/Cargo.toml
cargo test --locked --manifest-path engine/eidolith/Cargo.toml --test infinitum_expedition
cargo build --locked --release --target aarch64-linux-android --manifest-path engine/eidolith-rupture/Cargo.toml
gradle -p android/rupture -PruptureRustLib="$PWD/engine/eidolith-rupture/target/aarch64-linux-android/release/libeidolith_rupture.a" assembleRelease lintRelease
```

Use the dedicated Rupture signing identity and validate the release signature and 16 KiB APK/ELF alignment before distribution. The experimental x86 Android smoke package is built with `-PruptureAbi=x86_64` and the corresponding Rust static library; do not distribute that as the ARM64 release.
