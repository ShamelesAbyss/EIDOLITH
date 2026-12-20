# Verification scope

The extraction was compared with Vesperwake `7c798f1` and tested without the game checkout on the build path.

| Check | Evidence |
| --- | --- |
| Rust core | Release suites pass in the default build (82 checks) and with the Vesperwake adapter enabled (84 checks). The upstream Android source audit is opt-in and does not substitute for the standalone tests. |
| Rust FFI | Six release checks pass in each feature configuration. |
| Native contracts | LUMEN budget/glyph, staging, orientation and lifecycle, plus C ABI layout, pass with C++17 warnings-as-errors and UBSan. |
| Neutral Rust example | Generates a bounded world, moves its actor/camera, queues audio and exports timing evidence. Cadence in this deterministic host example is a fixture, not device FPS. |
| Desktop Vulkan sample | Compiles and links with the generic ABI. The local verifier has no Vulkan driver; actual software rendering is a separate CI step. |
| Android bridge | Kotlin declarations match the renamed JNI exports. The independent native library and sample build have a dedicated CI job; physical Android qualification is separate. |
| Publication audit | Explicit source allowlist, fresh history, exact upstream checks of the two tiny synthetic binary fixtures, and credential/private-information pattern checks. No app signing material, personal data, original world saves, game artwork, or exported device reports are included. |

The upstream Vesperwake APK was exercised on a real Fold. That does **not** certify this standalone Android sample, the next engine release, phone panel FPS, or a different game's integration.
