# Changelog

## 0.1.0 — The Long Horizon

First official public release of the standalone EIDOLITH engine, consolidating WorldForge I–IV, the Vulkan Observatory, multi-platform developer SDKs, and the Android Horizon Lab app.

- **WorldForge I — Continental:** Continuous integer-lattice terrain (`Tiny` through `Titanic`), oceans, climate provinces, deep strata, caves, region-owned ecology, and `WorldForgeV1` C host bridge.
- **WorldForge II — Living Landscapes:** Bounded `[material, moisture, light, geology]` render snapshots, terrain character metrics, C++ reference shading, and Vulkan compute readback verification.
- **WorldForge III — The Discovery Gap:** Route oracle, step-verified traversal witnesses, Bresenham LOS blind walkers, and opt-in `V2Reachable` placement (`100.0%` supported across `3,584` regression worlds).
- **WorldForge IV — The Long Horizon:** Opt-in `eidolith-horizon` crate (`#![forbid(unsafe_code)]`, zero external dependencies, MSRV 1.70), `EHPG` v1 sparse/dense paged edit overlay with opaque provenance payloads, `EHS1` immutable generation-addressed multi-region store with atomic `CURRENT` commit marker, crash recovery & stale-lock recovery, read-only `RecoveryInspector`, `EWFG`/`EHSA` migration, 10-category RAII `BudgetLedger`, LRU/SLRU cache, bounded multi-worker pool with strict session receipts, and additive C ABI v2 (`--features horizon-v2`).
- **Desktop & Hardware Vulkan:** Staged C11 & C++17 consumers (`/W4 /WX`), Vulkan Observatory compute renderer & readback harness (`NVIDIA GeForce RTX 4070 Laptop GPU`), bit-exact cold reopen captures.
- **Android Horizon Lab (`v0.2.1`, `versionCode=3`):** Direct Vulkan `VK_KHR_android_surface` presenter with cardinal `preTransform` matching and `VK_SUBOPTIMAL_KHR` recreate-loop fix (resolving the `9,456/9,456` swapchain recreation defect observed on Pixel 10 Pro Fold PowerVR DXT), `WindowInsets` system-bar/gesture/cutout padding, pinned `JSON`/`TXT` exports, emergency `STOP`, thermal/storage guards, and 7 bounded stress presets.
- **Compatibility:** Existing `eidolith` defaults, `WorldSession` (`MAX_EDITS = 262,144`), `WorldForgeV1` ABI, `android/sample`, and Vesperwake extraction provenance (`7c798f1`) remain unchanged.

## 0.1.0 · First Light (Initial Extraction)

- Establish EIDOLITH as an independently versioned engine, extracted from the Fold-tested Vesperwake baseline (`7c798f1`).
- Preserve the Rust runtime, versioned C interfaces, LUMEN Vulkan renderer and shaders, native audio, and offline diagnostic contracts.
- Keep Vesperwake compatibility code named and isolated from the example client; preserve source provenance and omit game content and production release credentials.

See [verification scope](docs/verification.md) and [WorldForge IV evidence](docs/worldforge-iv-evidence.md) for what each milestone actually exercised.
