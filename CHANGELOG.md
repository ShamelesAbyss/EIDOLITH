# Changelog

## 0.5.0 — Noosphere

Extends EIDOLITH `v0.4.0 — LEVIATHAN` with six coordinated, pure safe Rust (`#![forbid(unsafe_code)]`, zero external crates, MSRV `1.70+`) subsystems for evolving worlds and adaptive artificial minds, plus the additive `eidolith_noosphere_v1` C11/C++17 SDK. Preserves all prior LEVIATHAN modules, ABIs, and PR #10 Phase 1 primitives.

### Added
- **CORTEX (`eidolith::cortex`):** Shared immutable CSR network templates (`MAX_HIDDEN = 512`, `MAX_EDGES = 8,192`), contiguous per-agent state slabs (`632 B/agent` at `20,000` frozen `32n` recurrent agents), generation-checked handles (`world_id` tagged), `Dense`/`SparseCsr` bit-exact parity, deterministic `1/2/4/8`-thread batch inference, masked-softmax three-factor policy-gradient eligibility-trace learning (`executed_action`, EMA `reward_baseline`, local hidden credit), `infer_explored()`, and full learner-state snapshot/restore roundtrips.
- **HYPERION (`eidolith::hyperion`):** Persistent bounded `HyperionExecutor` worker pool (`4.4×` faster than per-call scoped threads at `8t` on `16,384` items with exact hash parity) with RAII `BatchChunkGuard` panic-unwind ordering and full-generation `recover_workers()`, plus an 8-phase deterministic `HyperionWorld` with stable 64-bit `EntityId`, move deduplication, atomic cross-chunk migrations, bounded spatial queries, fairness aging, residency-capped sorted cross-region mailboxes, `4096×4096` qualified / `8192×8192` stretch addressable worlds, and explicit `Full/Reduced/Dormant/RegionalAggregate` counts.
- **HEREDITAS (`eidolith::hereditas` v2 additive):** Versioned `GenomeSchema` (numeric + categorical + dominance rules), `NeuralGenomeDescriptor`, deterministic `express_phenotype`, asexual/sexual recombination, `LineageRegistry`, `DiversitySummary`, and `ResearchFitnessHarness`.
- **MNEMOSYNE (`eidolith::mnemosyne`):** Six bounded typed memory banks (working, spatial, associative, episodic, social, skill), strict privacy boundary, range-checked social transfer, `MNM1` v2 codec with legacy `v1 → v2` migration, backward-compatible `BRN1` learner-state persistence, `GEN1`/`ENCP` packaging, CRC-32 integrity validation, transactional restore, and thread/crash-safe atomic file commits (`AtomicU64` unique temp + `create_new` + `sync_all` + atomic rename).
- **BIOSPHERE II (`eidolith::biosphere_v2`):** Explicit `TopologyMode::{TopDownElevation, SideViewGravity}` (`SideViewBiosphereAdapter`), lazy `4096×4096` qualified / `8192×8192` experimental stretch sparse chunks, monotone slosh-free water equalization, exact integer water conservation ledger, double-buffered cross-chunk flux, fire/lava/ice/regrowth, protected structures, `harvest_vegetation()`, `sense_directional()`, `BSP2` sparse delta codec (`8,799 B` invariant across `256²..8192²`), and strictly read-only render snapshots.
- **SYNAPSE (`eidolith::synapse`):** Strictly read-only `NeuralSnapshot`, `SimulationTelemetrySnapshot` (`+4.7%` overhead with sampled full hash, exact disabled==enabled state hash parity), bounded `GraphPacket` + LUMEN II `OverlayQuad` projection, `HeatmapPacket`, fixed-capacity `FlightRecorder`, and JSON/CSV exporters.
- **Additive C11/C++17 SDK (`eidolith_noosphere_v1`):** `eidolith_noosphere_v1.h`, `eidolith_noosphere.hpp` (including `restore_checkpoint`), `src/noosphere_v1.rs` (including `eidolith_noosphere_restore_checkpoint_v1`), C11/C++17 conformance tests, Linux x64 CI (`-fsanitize=undefined`), and Android ARM64 `libeidolith_ffi.a` (`HAS_NOOSPHERE_SYMBOL=1 HAS_RESTORE_SYMBOL=1 HAS_LEVIATHAN_SYMBOL=1 HAS_3D_SYMBOLS=0`, 16 KiB `0x4000` ELF alignment).
- **Examples & Grand Trials:** `noosphere_quickstart_examples`, `noosphere_civilization_scenario` (8-seed 5-cohort learning study), `noosphere_consumer_validation` (4/4 fixtures: DEMIURGE/NOEMA/VESPERWAKE/Tactical), `noosphere_tactical_alife_scenario`, `noosphere_grand_trials` (N01–N08 with configurable `--soak-secs`, verified `600.00s` continuous soak), and `tests/noosphere_integrated.rs`.

## 0.4.0 — Leviathan

Expands EIDOLITH with eight pure safe Rust (`#![forbid(unsafe_code)]`, zero external crates, MSRV 1.70+) reusable simulation subsystems, deterministic `std::thread::scope` parallelism, upgraded LUMEN II Vulkan shaders (`kMaxOverlayQuads = 16,384`), and the additive `eidolith_leviathan_v1.h` C ABI.

### Added & Upgraded
- **KINETICS II (`eidolith::kinetics_v2` & `eidolith::kinetic`):** Fixed `SpatialGrid` O(1) bucket linking with stack-deduped culling (zero heap alloc); added `KineticsWorld2D` SoA physics with generational handles, `Aabb`/`Circle`/`CapsuleY`/`Obb` colliders, swept segment/circle-vs-AABB TOI & sub-stepped CCD (`max_step <= 0.20`), slopes (45°/26.5°), one-way drop-through, moving platforms with rider carry & crush guard, mass-weighted impulse + Coulomb friction, dedicated knockback channel, Archimedes buoyancy + quadratic fluid drag + currents, XPBD fracture ropes, tangential-conserving grappling pendulum, dynamic hitboxes, and `EK2V2` codec.
- **Projectile Supremacy (`eidolith::projectiles`):** Zero-allocation generational SoA `ProjectileWorld2D` (default `2,048`, max `8,192`) covering all 13 projectile archetypes concurrently, swept terrain/target CCD, piercing ring, ricochets, homing, directional shield block, melee deflection, precision parry reflection (`1.25×` speed, `1.5×` damage), terrain-occluded AoE blasts emitting `TerrainReactionRequest`, and 5 `ProjectileFormation` generators.
- **Physical Combat Engine (`eidolith::combat`):** 360° directional `WeaponClass`/`SwingTrajectory` swept melee arcs with wall LoS occlusion, multi-enemy deduplication, locomotion-orthogonal combat readiness (ground/jump/fall/swim/climb/flight/grapple/mount), guard/parry/counterattack, poise/stagger, armor + elemental resistances, fixed `[StatusSlot; 6]` DoTs, 4 elemental status synergies (`Conduct`, `Conflagrate`, `Shatter`, `ThermalShock`), and bounded `CombatEventBuffer`.
- **Intelligent Hostile Ecosystems (`eidolith::ecosystem`):** Zero-alloc SoA `EcosystemWorld2D` (1,000+ entities) with LoS-occluded vision cones, acoustic hearing impulses, threat tables, pack alerts/flanking, ambush/retreat/predator-prey ecology, 6 locomotion navigators (`Ground`/`Flight`/`Aquatic`/`Burrow`/`Climb`/`LargeBoss`), budgeted flat-buffer `PathRequestQueue` (`256` node expansions/tick), and 4-tier activation (`Near`/`Mid`/`Far`/`Background` 1 Hz ledger).
- **Boss Engine Expansion (`eidolith::boss_engine`):** Multi-stage phase transitions/enrage, ring-buffered arc-length connected `SegmentedChainRig`, destructible armor/appendages exposing weak points & disabling attacks, `FlightManeuver`/`GuardianStance`/`SubterraneanSpline` rigs, `AdaptiveDirector`, and guaranteed readable telegraph/opening windows.
- **WorldForge Living Terrain (`eidolith::living_terrain`):** Sparse `16×16` dirty-chunk overlay (`[u64; 4]` bitmask, `tzcnt`), integer conservation audit, falling sand/silt/ash + gravel arch jam, water `0..=1000` + hydrostatic column head + waterfalls, viscous lava + water-lava obsidian/stone quenching + steam, integer `temp_d10` heat propagation/ignition (checking combustion before diffusive cooling), ice freeze/melt hysteresis, waterfall erosion respecting `protected` player structures, vegetation/untouched crystal regen, and `ELT1` sparse codec.
- **LUMEN II (`eidolith::lumen_v2` & `native/lumen`):** Quality presets (`Low`/`Medium`/`High`/`Ultra`), incremental RGB `LumenLightGrid2D` with material transmittance/shadows/flicker, `8,192`-cap SoA `LumenParticleSystem2D`, single-pass pixel-art shader upgrades (`FX_EMISSIVE_GLOW`, `FX_WATER_REFRACT_REFLECT`, `FX_VOLUMETRIC_FOG`, `FX_WEAPON_TRAIL`, `FX_PARTICLE`) keeping 32-byte `PushConstants`, regenerated SPIR-V headers, and `kMaxOverlayQuads = 16,384`.
- **Deterministic Parallelism & C ABI (`eidolith::parallel`, `eidolith-ffi::leviathan_v1`):** `std::thread::scope` indexed deterministic pool (`1t` vs `8t` bit-exact) and additive `eidolith_leviathan_v1.h` ABI v1.

### Compatibility
- All prior `v0.1.0`–`v0.3.0` ABIs (`worldforge_v1`, `frame_v1`, `engine_v2`, `runtime_v2`, `horizon_v2`, `cosmogenesis_v4`) and `worldforge_pin.py` anchor lines remain preserved.
- Horizon Lab Android app bumped to `versionCode = 7`, `versionName = "0.4.0-leviathan"`.

## 0.3.0 — Infinitum

Delivers the **Operation Infinitum** subsystem expansion built on immutable `v0.2.0 | CONVERGENCE`: **Lumen** atmosphere & material shading, **Resonance** terrain acoustics & audio bus mixer, **Kinetics 2D** rigid-body spine with breakable links & `EK2D` persistence, a **coupled end-to-end expedition** on naturally generated `WorldPlan` terrain, **Creator Content Packs** (`ContentPackV1`), additive C ABI acoustics tracing, and **Universalis U1/U2/U3** multi-material 3D meshing, multi-LOD, swept 3D collision & cube-sphere planetary coordinates.

### Added & Upgraded
- **WorldForge — Seamless Deep Furnace (`pipeline.rs`):** Replaced the flat `y = 3/4 * height` transition with a seeded coordinate-continuous wave (`DOMAIN_THERMAL`) eliminating the horizontal furnace stripe across all seeds.
- **LUMEN 2D Atmosphere & Shading (`eidolith::lumen_atmosphere`):** Continuous 5-regime `BiomeAtmosphereWeights`, temporal hysteresis `AtmosphereBlender` (prevents single-tile sky snaps), `MaterialAppearance` for all 32 `CosmoMatter` IDs (albedo, roughness, reflectivity, emission, transmittance, water caustics), and `render_lit_cross_section_rgb()` driven by incremental `LightingField`.
- **RESONANCE Audio Runtime (`eidolith::resonance_acoustics`):** Bresenham terrain ray-cast occlusion through `CosmoMatter`, 8-ray cavern enclosure reverb, material-dependent impact synthesis, soft `tanh` headroom guard (`|s| <= 1.0`), 6-bus `BusMixer` (gain/mute/ramp), `AudioEventDeduplicator` (prevents reload duplicates), `synthesize_ambience_bed()`, and playable 48 kHz 16-bit stereo PCM `.wav` export (`resonance_lab_wav`).
- **KINETICS 2D Rigid-Body Spine (`eidolith::kinetic_bodies`):** Deterministic `Shape2D::Aabb`/`Circle`, sub-stepped swept CCD anti-tunneling through 1-tile barriers, restitution/friction, fluid buoyancy/drag, 4-pass vertical stacking, `BreakableLink` fracture events, `raycast_tiles()`, deduplicated `TriggerTracker`, `wake_bodies_near_edit()`, `EK2D` v1 mid-flight save/reopen codec, and direct `KineticContactEvent::to_impact_trigger()` feeding Resonance.
- **Coupled End-to-End Expedition (`eidolith::infinitum_expedition`):** Discovers a natural perched-reservoir `WorldPlan` site and couples Alchemy, incremental Lighting (bit-for-bit parity vs `rebuild_reference()`), Kinetics 2D breakable span collapse, Biosphere ecology, AI flee response, and Resonance stereo WAV mix vs an untouched sibling control (`infinitum_expedition_demo`).
- **Creator Content Packs (`eidolith::content_pack`):** Versioned `ContentPackV1` with strict validation, FNV-1a digest, and two distinct rulesets tested on the unchanged core.
- **Additive C ABI (`eidolith-ffi` `--features cosmogenesis-v4`):** Added `eidolith_cosmo_v4_trace_acoustics()` preserving full binary compatibility with `COSMO_V4_ABI_VERSION == 4`.
- **UNIVERSALIS U1/U2/U3 (`eidolith-cosmogenesis-3d` — `PROTOTYPE_ONLY`, excluded from 2D Android):** Complete 6-face neighbor-culled `BrickMesh` extraction with outward CCW winding & unit normals, naive-mesher seam negative control, `EU3D` v1 edit codec, multi-material `sample_voxel_material()`, multi-LOD `extract_brick_mesh_lod()`, `raycast_voxels_3d()`, swept `RigidBody3D`, `CubeFace` cube-sphere coordinates, `rebase_sector_offset()`, and `universalis_3d_lab` 3-panel triptych rasterizer (lit / normal / depth).

### Compatibility
- `v0.2.0` tag remains immutable; `WorldForgeV1`, `Horizon v2`/`EHS1`, `cosmogenesis-v4` ABI v4/`EHS2` v2, and `vesperwake-adapter` remain preserved and backwards-compatible.
- Horizon Lab Android app: `versionCode = 6`, `versionName = "0.3.0-infinitum"` (`HAS_3D_SYMBOLS=0`; QA APK signing remains `BLOCKED_EXTERNAL` pending host keystore password).

## 0.2.0 — Convergence

Consolidates **WorldForge VI (Cosmogenesis)** (PR #6) and **WorldForge VII (Overdrive)** (PR #7) onto the animated Eclipse `main` baseline into one coherent standalone engine release, resolving all eight Convergence audit findings (A–H).

### Added & Consolidated
- **WorldForge VI — Cosmogenesis (`eidolith::worldforge::cosmogenesis`):**
  - Canonical `ECDS` v1 `WorldDescriptor` supporting all 7 sizes (`Tiny` through `Titanic`), signed 64-bit seeds (including `-71432969`, `i64::MIN`, `i64::MAX`), canonical modifier bitfields, and twin world-ID isolation.
  - Bounded `WorldPlan` across 512+ seeds (`<= 12,752 B` on `Titanic`), asymmetric coasts, sky archipelago, deep furnace, 4 void mechanisms + solid-rock control, 5 subsurface habitats, multi-chunk structure reservations, and `32` `CosmoMatter` definitions.
  - 35-stage generation pipeline specification with transitive halo computation and genuinely progressive `execute_staged_rect()` / `PassInspector` stage digests and tile-diff tracking (Audit A).
  - Fixed-step `AlchemySolver` with exact integer conservation, 11 material interaction studies, cross-page exactly-once transfer protocol, bounded `SupportGraph`, anti-tunneling swept `RigidBody`, flora/fauna/hint-walker behaviors, and causal DAG attribution.
  - Opt-in **`EHS2`** atomic commit store (`eidolith-horizon::cosmo_store`) with crash recovery between staging and `CURRENT_EHS2`, CRC/truncation/version/magic fault guards, and explicit lossy-downgrade refusal.
  - Opt-in **`cosmogenesis-v4`** C ABI & C++17 RAII wrapper (`eidolith_cosmogenesis_v4.h`, `eidolith_cosmogenesis.hpp`) plus isolated `native/cosmogenesis-cpp` reference probe and second detached client.
  - Experimental **`OpenFrontier`** (±950M origin rebasing) and standalone **`eidolith-cosmogenesis-3d`** brick mesh/seam feasibility prototype (excluded from 2D Android builds).
- **WorldForge VII — Overdrive (`eidolith::worldforge::overdrive`):**
  - `RevisionedViewCache` (stationary no-op, 1-tile strip scroll, world-switch rebuild) and `FlightRecorder` (bounded pre-stall ring buffer), now actively wired into `EidolithCosmoSessionV4` (Audit G/H; cache cleared on `EHS2` load).
  - True incremental RGB `LightingField` (`apply_emitter_added`, `apply_emitter_removed`, `apply_tile_changed`) verified bit-for-bit against `rebuild_reference()` (Audit B).
  - `ActiveAlchemySolver` with incremental `tracked_mass`, reusable `batch_scratch`, stack-allocated neighbor targets, zero per-tick sleeping-rock scans, and independent `audit_mass_exact()` (Audit C).
  - Schedule-invariant `EcologySim` (`advance_to()` steps tick-by-tick without lossy `.min(16)` clamping; reload-idempotent) (Audit D).
  - `broken_ridge` natural site discovery paired with explicit `run_broken_ridge_synthetic_fixture()` and `run_broken_ridge_on_generated_world()` against real `WorldPlan` terrain (Audit E).
  - `overdrive_10k_survey` negative control replaced with genuine `side_balance_passes()` detector rejecting a forced `(1000, 0)` bias (Audit F).
  - Desktop Vulkan compute shader verification (`native/overdrive-vk/cosmo_vk_verify.cpp` dispatching `cosmo_render.comp.spv` with pixel readback) and `verify_10m_overdrive` 10-million-edit cold-process harness.
- **Horizon Lab (`versionCode = 5`, `versionName = "0.2.0-convergence"`):**
  - Preserves PR #5 quarter-turn rotation repair, adds 32-material `renderCosmoVulkanFrame` with persistent scratch buffers, `fence_in_flight` guard, `sem_done_per_image`, `handleLock`, monotonic rate guard (`warming up` until valid window), API 35 insets, and 8 connected destinations.
  - **Note:** QA APK signing (`eidolith-horizon-lab-qa.jks`) remains `BLOCKED_EXTERNAL` (password not configured on build host); unsigned APK verification passes 16 KiB ZIP/ELF alignment and JNI export checks.

### Compatibility
- `WorldForgeV1`, `Horizon v2`, `EHS1`, legacy `WorldSession` (`MAX_EDITS = 262,144`), and `vesperwake-adapter` remain unchanged and explicitly selectable.
- Engine semver is unified at `0.2.0`; `cosmo-v4` ABI version is `4`; `EHS2` store version is `2`; Horizon Lab `versionCode` remains monotonically non-decreasing (`5`).
- See [Convergence acceptance](docs/convergence-acceptance.md) and [v0.2.0 release notes](docs/release-v0.2.0.md) for exact verified commands, benchmarks, and remaining external gates.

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
