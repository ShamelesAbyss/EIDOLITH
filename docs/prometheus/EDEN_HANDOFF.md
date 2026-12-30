# Operation Prometheus → Operation Eden / Atelier Handoff

**Scope:** Reusable engine-side technologies and production-ready asset artifacts produced on branch `feat/operation-prometheus` of `EIDOLITH`.  
**Companion Repo Policy:** `Vesperwake` and `Chimera-Foundry` were treated strictly **read-only**. Zero modifications were made to Astra's branches, signing directories, or live assets.

---

## 1. Compatibility with Chimera Foundry Atelier Rules

Per `D:\chimera-atelier-production\atelier\HANDOFF.md` and `MOTION-STANDARD.md`:

- **Coordinate Origin:** Top-left `(0, 0)` in native logical pixel units.
- **Atlas Gutters:** `2 px` edge-extruded gutters around every packed frame rectangle. Split strictly using manifest rectangles (`x`, `y`, `w`, `h`).
- **Alpha Channel:** Straight (unpremultiplied) RGBA8 alpha in every exported PNG.
- **Per-Frame Metadata:** Each manifest frame exports `name`, `clip`, `frame_index`, `facing`, `rect`, `pivot_px`, `duration_ms`, and named logical `anchors` (`head_socket`, `cap_light`, `hand_l`, `hand_r`, `foot_l`, `foot_r`).
- **Glow-Off Preview:** `ICONOGRAPH` exposes `BakeConfig::glow_enabled` so every luminous creature/prop ships with a flat glow-off readability frame alongside the final glow-on frame.
- **No-Sliding Locomotion Gate:** `ANIMA` pins each stance foot to exact world-space coordinates during its uninterrupted contact interval and solves hip→knee→ankle angles analytically via 2-bone IK. Exported `demo_b_mycelith_contacts.json` matches the exact schema of `atelier/tools/check_locomotion.py` (`samples[].time_ms`, `root_px`, `contacts[{id, limb, local_px}]`) and passes with `--max-drift 1.5`.

---

## 2. How Vesperwake / Eden Can Consume Prometheus Outputs

1. **Pre-Baked 2D Sprite Atlases (Zero Runtime Cost Change)**
   - Copy `demo_b_mycelith_atlas.png` + `demo_b_mycelith_manifest.json` (or regenerate any seed/variant via `DAEDALUS` specs).
   - Sample straight alpha; premultiply in the destination renderer only if required.
   - Resample clip phase from game velocity — do **not** double-apply authored root displacement on top of game-owned movement.
2. **Physical Modal Audio & WAV Banks**
   - `demo_c_material_impacts.wav` and `demo_d_sanctuary_soundscape.wav` are standard 48 kHz 16-bit stereo RIFF/WAVE files generated purely from `CHROMA` + `eidolith::resonance_acoustics`.
   - Or call `eidolith_prometheus::sonora` offline at build time to bake material-specific footsteps/impacts per biome.
3. **Optional `ContentPackV1` Integration**
   - `EIDOLITH`'s existing `ContentPackV1` validates simulation settings and material albedo overrides — it does **not** yet validate sprite animation atlases. A lightweight importer remains a clean follow-up once Eden selects target assets.
4. **Core ABI Untouched**
   - `COSMO_V4_ABI_VERSION == 4` and Android 2D `HAS_3D_SYMBOLS=0` remain completely preserved.

---

## 3. Maturity Classification Ledger

| Capability | Status Label | Notes |
| --- | --- | --- |
| 14-reference research archive & licensing firewall | **Verified** | Primary-source SHAs, dates, SPDX & custom license text checked |
| `math` (RNG, SHA-256, noise, Worley, OKLab, Quat) | **Implemented / Unit-Tested** | Zero deps, `#![forbid(unsafe_code)]` |
| `png` (RGBA8/RGB8 deterministic encoder + bitmap font) | **Implemented / Verified** | Byte-exact PNG output, readable by standard decoders |
| `morphos` (SDF CSG, raymarch, AO, shadows, `.obj` mesh) | **Implemented / Verified-Host** | Offline/build-time CPU generation |
| `chroma` (11 materials + Gray-Scott RD + modal props) | **Implemented / Verified-Host** | Seamless tile generation + `CosmoMatter` bridge |
| `flora` (4 L-system + golden-angle families + `EcoPatch`) | **Implemented / Verified-Host** | Demo A showcase + `.obj` export |
| `anima` (`Mycelith` 15-bone rig, 2-bone IK, 5 clips) | **Plant-Tested (Host)** | Verified by ARGUS & `atelier/tools/check_locomotion.py` |
| `iconograph` (G-buffer, OKLab quant, sel-out, atlas) | **Implemented / Verified-Host** | Straight alpha, 2 px gutters, glow-off support |
| `sonora` (modal synth, SFX, formant voice, ambience) | **Implemented / Verified-Host** | 48 kHz stereo PCM WAV, `|s| <= 1.0` |
| `argus` (QA metrics + `WorldPlan` probe) | **Implemented / Verified-Host** | Deterministic check against real EIDOLITH systems |
| `daedalus` (JSON asset specs) | **Prototype / Implemented** | Human- & agent-readable specs; full GUI editor is future work |
| Live Vesperwake in-game integration | **Not Started** | Handed off read-only for Astra / Eden team |
| Pixel 10 Pro Fold (GrapheneOS) runtime telemetry | **UNMEASURED** | Owner physical device check required before mobile perf claims |
