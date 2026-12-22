# EIDOLITH WorldForge VI (Cosmogenesis) — Adoption Guide for Astra

> **Isolation guarantee:** No changes were made in Vesperwake, Chimera Foundry, or EIDOLITH-Diagnostics. This guide provides an immutable, opt-in handoff so Astra can evaluate Cosmogenesis safely without interrupting her active game.

## 1. Exact Engine Pin & Features

- **Repository:** `https://github.com/ShamelesAbyss/EIDOLITH`
- **Branch:** `feat/worldforge-vi-cosmogenesis` (parent: `cfee2f885fd3e5706e628edc326c7ec5327b233c`)
- **Crates (all zero external dependencies, Rust 2021, `rust-version = "1.70"`):**
  - `engine/eidolith` — default features unchanged; opt-in `Profile::Cosmogenesis = 3` and `eidolith::worldforge::cosmogenesis::*`
  - `engine/eidolith-horizon` — `EHS1` v1 unchanged; opt-in `cosmo_store` (`EHS2` atomic extension)
  - `engine/eidolith-ffi` — opt-in `--features horizon-v2,cosmogenesis-v4`
  - `engine/eidolith-cosmogenesis-3d` — **optional standalone crate** (DO NOT add to Android 2D builds; imposes zero weight on 2D consumers!)

## 2. Backwards Compatibility

| Existing Surface | Status |
|---|---|
| `WorldForgeV1` C ABI (`eidolith_worldforge_v1.h`) | Unchanged |
| `Horizon v2` C ABI (`eidolith_horizon_v2.h`) | Unchanged |
| `Profile::Classic = 1` & `Profile::Continental = 2` | Bit-identical |
| `EHS1` v1 stores & `EHPG` v1 page blobs | Byte-compatible; startup reads `<= 3` files |
| `android/sample` | Unchanged |

Old readers encountering `Profile::Cosmogenesis (3)` or `EHS2` safely refuse them instead of misinterpreting extended materials (`11..=31`).

## 3. Material Mapping (`CosmoMatter` → Legacy Preview)

`CosmoMatter` preserves IDs `0..=10` **exact** (`Air`..`Bedrock`) and adds `11..=31`:
- `11..=16`: `Topsoil`, `Loam`, `WetClay`, `Silt`, `Gravel`, `Peat`
- `17..=21`: `Chalk`, `Shale`, `Basalt`, `CrystalHost`, `ShellBand`
- `22..=23`: `Timber`, `CharredWood`
- `24..=27`: `Steam`, `Smoke`, `Oil`, `Corrosive`
- `28..=31`: `Crust`, `Ash`, `Resin`, `OreVein`

Use `CosmoMatter::to_legacy_exact()` for lossless conversion (returns `None` for `11..=31`). Never silently downgrade an `EHS2` store containing extended materials back to `EHS1`.

## 4. Recommended Adoption Sequence (Zero Risk to Vesperwake)

1. **Read-only comparison first:** Build a `WorldPlan` from a canonical `WorldDescriptor` alongside Vesperwake's current generator and inspect silhouettes, fault offsets, and habitats.
2. **Disposable same-seed twin second:** Open two distinct `world_id` values sharing seed `-71432969` or `20261220` under `EHS2` and confirm edits stay completely isolated.
3. **Independent playable A/B third:** Wire `eidolith_cosmogenesis_v4.h` (or the RAII C++17 `eidolith::cosmo::Session` wrapper) on one dedicated owner thread; keep all game quests, characters, bosses, inventory, and lore strictly in Vesperwake.
4. **Gated rollout last:** Gate `Profile::Cosmogenesis` behind a new-world toggle only; never auto-upgrade existing player saves.

## 5. Rollback

Disable `--features cosmogenesis-v4` (or omit `eidolith-cosmogenesis-3d`). All legacy `WorldForgeV1`, `Horizon v2`, and `EHS1` code paths remain untouched.

## 6. Threading, Atomicity & Pitfalls

- **Owner-thread affinity:** All calls on `EidolithCosmoSessionV4 *` and `EidolithHorizonV2 *` must occur on one owner thread without overlap.
- **No silent downgrade:** `CosmoWorldState::can_export_legacy_ehs1()` returns `false` if extended materials, rigid bodies, or pending cross-page transfers exist.
- **Audio replay:** Call `WorldEventLog::silence_loaded_history()` on load so historic impacts never replay sound effects on reopen.
- **Duplicate symbols:** Link only ONE copy of `libeidolith_ffi.a` per final shared library.
