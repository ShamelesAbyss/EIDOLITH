# Operation Prometheus — Measured Results & Benchmarks

**Host Environment:** Windows 11 Home (`x86_64`), Intel Core i9-14900HX (24C/32T), 32 GiB RAM, NVIDIA GeForce RTX 4070 Laptop GPU (8 GiB VRAM)  
**Toolchain:** `rustc 1.100.1`, `cargo 1.100.1`, `python 3.14.3`  
**Worktree / Branch:** `D:\eidolith-prometheus` · `feat/operation-prometheus` (branched from `v0.3.0` / `1d0e716`)  
**External Rust Crates:** `0` · **External Binary Artwork Dependencies:** `0` · **Safety:** `#![forbid(unsafe_code)]`

---

## 1. Automated Test & Cross-Repo Gate Results

| Gate | Command / Scope | Exact Measured Result |
| --- | --- | --- |
| **`eidolith-prometheus` core suite** | `cargo test --manifest-path engine/eidolith-prometheus/Cargo.toml` | **9/9 PASS** (`0.60 s`) |
| **`eidolith-prometheus` Clippy** | `cargo clippy --all-targets` | **PASS** (`0` errors, `0` warnings) |
| **Baseline `eidolith` (`resonance_acoustics`)** | `cargo test --test resonance_acoustics` | **3/3 PASS** (`0.07 s`) |
| **Baseline `eidolith` (`overdrive_core`)** | `cargo test --test overdrive_core` (debug vs `--release`) | Debug: 10/11 PASS, 1 upstream panic (`pipeline.rs:589` multiply overflow without `.wrapping_mul`); `--release`: **PASS** (`audit_a_staged_pipeline_produces_real_stage_diffs` verified ok). Left `engine/eidolith` unmodified as scoped. |
| **Chimera Foundry Atelier no-sliding gate** | `python D:\chimera-atelier-production\atelier\tools\check_locomotion.py evidence/demo_b_mycelith_contacts.json --max-drift 1.5` | **PASS** (`EXIT=0`): `walk_l_cycle0`: `0.0 px` drift (4 samples); `walk_r_cycle0`: `0.0001 px` drift (4 samples) |
| **ARGUS World Exploration Probe** | Real `WorldPlan` + `LightingField` + `EcologySim` + `AiActor` (`seed=20261230`) | **PASS**: `lighting_parity_exact=true`, `ecology_reload_idempotent=true`, `ai_reacted_to_noise=true` |

---

## 2. Demo Outputs & Quality Metrics

- **Demo A — The First Forest (`demo_a_first_forest.rs`):** 4 procedural species (`CanopyOak`, `AlpineSpire`, `RiparianWillow`, `AbyssalMycelium`), `EcoPatch` growth/stress sheet, 5-stage ICONOGRAPH breakdown, surface-nets `.obj` mesh (`branches=12`, `clusters=6`, `obj_verts=2,088`, `obj_tris=4,198`).
- **Demo B — The First Creature (`demo_b_first_creature.rs`):** `Mycelith` 15-bone rig across 5 clips (`34` frames total), `480×300` straight-alpha atlas with `2 px` extruded gutters, `orphans=0`, `contrast=9.82`, `walk_churn=0.502`, `pin_drift_px=0.000000`, `drift_ok=true`, plus 48 kHz stereo vocalizations & mossy footsteps.
- **Demo C — The Material Library (`demo_c_material_library.rs`):** All **11 procedural PBR materials** (`Wood`, `AncientStone`, `Bark`, `Moss`, `EnchantedMetal`, `Crystal`, `Fabric`, `Water`, `FungalTissue`, `Volcanic`, `CorruptedMatter`) at `72×72` seamless resolution (albedo, tangent normal, height, roughness/emission), 5×4 seed-variation sheet, and `11` individual modal impact WAVs + `12 s` sequence WAV.
- **Demo D — The Living Diorama (`demo_d_living_diorama.rs`):** *Bioluminescent Fungal Sanctuary* (`320×180` native / `960×540` crisp 3× display), real `WorldPlan` terrain + `LightingField` RGB illumination + `EcoPatch` trees + animated planted *Mycelith* inhabitants + clipped reflective pool + curved spore vines + `6,000 ms` 48 kHz stereo soundscape.
- **Demo E — Clean-Room Reconstruction (`demo_e_reconstruction_test.rs`, `--release`):** Rebuilt **7 representative artifacts** twice inside isolated temp directories — **`all_artifacts_bit_exact=true`**, total **`789,623 B`** in **`1,254.36 ms`**:

| Artifact | Bytes | Run A (ms) | SHA-256 | Bit-Exact |
| --- | ---: | ---: | --- | :---: |
| `abyssal_tree.png` | 16,516 | 674.14 | `f3d5c00f1e5947f45c2bfe26f21604f5aa5862b38e6c840e6a89332fa7b16488` | **TRUE** |
| `abyssal_tree.obj` | 189,736 | 33.43 | `45065b4df06526a00a62da5df9f4b3056447d8afd4a4b95b65473efcc8d731b1` | **TRUE** |
| `mycelith_walk_02.png` | 12,668 | 366.61 | `08a3fb1431a0ba59eae25f78c15aa39b7dc659d2dded8ae3e8a5389147aecd88` | **TRUE** |
| `mycelith_contacts.json` | 1,527 | 0.05 | `64f027a355957376ab4bc21fb531b11381cb6b678afdbb8fdc7f0157f7b8be7d` | **TRUE** |
| `chroma_corrupted_64.rgb` | 12,288 | 26.11 | `d727aab23132a485da6c50cc995c57979aa4e28dbab3d9c723f7268894d730f4` | **TRUE** |
| `crystal_impact.wav` | 172,844 | 36.79 | `97205f69c3ddd4b69a681c378dcd590727c46eecf7f6628c38de8b73061da789` | **TRUE** |
| `sanctuary_2s.wav` | 384,044 | 117.24 | `72accda731d6ba117fe77278d61e4203528457902ef49d95cb58e21286e95c13` | **TRUE** |

---

## 3. Honest Remaining Limitations & Unmeasured Gates

- **Physical Pixel 10 Pro Fold (GrapheneOS):** **`UNMEASURED`** — desktop aspect-framing mockups (`demo_d_viewport_comparison.png`) do **not** substitute for real phone memory, thermal, or frame-time telemetry.
- **Live Audio Backends & Real-Time GPU Shaders:** Offline 48 kHz PCM WAV synthesis and CPU SDF baking are verified; live AAudio/WASAPI callbacks and Vulkan compute acceleration of `ICONOGRAPH` remain future work.
- **Companion Repos:** `Vesperwake` and `Chimera-Foundry` were untouched (`read-only`). Live in-game atlas import belongs to a follow-up handoff with Astra / Operation Eden.
- **Upstream `eidolith v0.3.0` Finding:** `src/worldforge/cosmogenesis/pipeline.rs:589` performs `u64::from(spec.id) * 0x9E37_79B9_7F4A_7C15` which overflows in debug builds (passes in `--release`); recommend changing to `.wrapping_mul(...)` in core `eidolith`.
