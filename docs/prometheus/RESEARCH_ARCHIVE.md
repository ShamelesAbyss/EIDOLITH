# Operation Prometheus — Research Archive

**Evaluated against:** `EIDOLITH v0.3.0 | INFINITUM` (`1d0e716`, Apache-2.0, pure safe Rust `#![forbid(unsafe_code)]`, zero external Rust crate dependencies, MSRV 1.70+)  
**Evaluation Date:** 2026-12-30  
**Worktree:** `D:\eidolith-prometheus` (branch `feat/operation-prometheus`)

Every shortened URL (`t.co/*`) was resolved to its real destination via HTTP `Location` headers and verified against the GitHub REST API. All commit SHAs, dates, star counts, and license identifiers below reflect primary-source metadata retrieved directly during this operation.

---

## Summary Matrix

| # | Original Link | Verified Repository | Evaluated Commit (Date) | License | Strategy Verdict | EIDOLITH Target |
| --- | --- | --- | --- | --- | --- | --- |
| 01 | `https://t.co/ERFZPAay8Y` | `Donchitos/Claude-Code-Game-Studios` | `abc0de79d6ce` (2026-11-09) | **MIT** | Study Only | DAEDALUS workflow patterns |
| 02 | `https://github.com/gamedev-skills` | `gamedev-skills/awesome-gamedev-agent-skills` | `07bce98d05ba` (2026-12-27) | **Apache-2.0** | Study Only | ARGUS playtest loop |
| 03 | `https://t.co/6sf1AXLQkF` | `CoplayDev/unity-mcp` | `bfc882ade43e` (2026-12-30) | **MIT** | Study Only | DAEDALUS inspection schema |
| 04 | `https://t.co/N5DaFWgHkk` | `ChiR24/Unreal_mcp` | `e2cef09126bf` (2026-12-30) | **MIT** | Study Only | DAEDALUS material/scene contract |
| 05 | `https://t.co/5GH2W0h6Nf` | `genex-games/genex-desktop` | `26d6e8d9a924` (2026-12-30) | **MIT** | Study Only | ARGUS visual verification |
| 06 | `https://github.com/ahujasid/mcp-for-blender` | `ahujasid/mcp-for-blender` | `b4b723bbe1f2` (2026-12-29) | **GPL-3.0** | **IP Firewall / Reject Inclusion** | Build native MORPHOS + ICONOGRAPH |
| 07 | `https://t.co/OBCFaOXHyb` | `microsoft/TRELLIS` & `microsoft/TRELLIS.2` | `193e0502b5cb` (2026-10-27) / `75fbf0183001` (2026-06-05) | **MIT** | Adapt Math Only | MORPHOS deterministic SDF/voxels |
| 08 | `https://t.co/vWih7xB1hT` | `VAST-AI-Research/UniRig` | `6793c6640ff0` (2026-06-04) | **MIT** | Adapt Concept | ANIMA procedural rig trees |
| 09 | `https://t.co/02DpHf5adI` | `Tencent-Hunyuan/HY-Motion-1.0` | `c71ea6c694d8` (2026-11-13) | **Custom Non-OSI** | **Reject Incorporation** | ANIMA analytical IK + foot pinning |
| 10 | `https://github.com/jaisurya-dev-art/rigby2d` | `jaisurya-dev-art/rigby2d` | `60bbd6a07085` (2026-12-28) | **Apache-2.0** | Reference / Future Bridge | ANIMA / Atelier atlas + sockets |
| 11 | `https://github.com/RodZill4/material-maker` | `RodZill4/material-maker` | `bc8ed144edba` (2026-12-24) | **MIT** | Adapt Math Only | CHROMA pure-Rust material engine |
| 12 | `https://t.co/jaxfQ1Yycf` | `ACE-Music/ACE-Step` & `ACE-Step-1.5` | `2571b814cadf` / `2e59c9d00d62` (2026-12-14) | **Apache-2.0 / MIT** | Offline Ref Only | SONORA deterministic motifs |
| 13 | `https://github.com/chr15m/jsfxr` | `chr15m/jsfxr` | `b7b6aa27d62f` (2026-05-05) | **Unlicense** | Adapt Math | SONORA procedural SFX synth |
| 14 | `https://github.com/hexgrad/kokoro` | `hexgrad/kokoro` (`Kokoro-82M`) | `dfb907a02bba` (2025-08-06) | **Apache-2.0** | Optional Offline Tool | SONORA formant vocal synth |

---

## Detailed Evaluations

### 01 — `Donchitos/Claude-Code-Game-Studios`
- **Original URL:** `https://t.co/ERFZPAay8Y` → `https://github.com/Donchitos/Claude-Code-Game-Studios`
- **Revision:** `abc0de79d6ce` (`main`, 2026-11-09) · **Stars:** 45,117 · **License:** MIT · **Primary Lang:** Shell
- **Capabilities:** 49 specialized AI agent roles, 75 workflow skills, and studio-hierarchy coordination templates.
- **Architectural Assessment:** Useful as a taxonomy for planning/review separation (design → architecture → implementation → visual QA → sign-off). Not executable engine code and carries no runtime relevance.
- **Decision:** **Study Only.** Keep EIDOLITH workflows lightweight and evidence-driven rather than importing large prompt packs.

### 02 — `gamedev-skills/awesome-gamedev-agent-skills`
- **Original URL:** `https://github.com/gamedev-skills` → `https://github.com/gamedev-skills/awesome-gamedev-agent-skills`
- **Revision:** `07bce98d05ba` (`main`, 2026-12-27) · **Stars:** 19,372 · **License:** Apache-2.0 · **Primary Lang:** Python
- **Capabilities:** 82 engine-aware game-dev skills and a "Game Loop" router that turns concepts into playable builds refined through playtests.
- **Architectural Assessment:** Clean Apache-2.0 license compatible with EIDOLITH. The core lesson is the tight generate → render → playtest → critique → refine loop.
- **Decision:** **Study Only.** Applied conceptually to `ARGUS` automated QA and our visual refinement pass.

### 03 — `CoplayDev/unity-mcp`
- **Original URL:** `https://t.co/6sf1AXLQkF` → `https://github.com/CoplayDev/unity-mcp`
- **Revision:** `bfc882ade43e` (`beta`, 2026-12-30) · **Stars:** 17,203 · **License:** MIT · **Primary Lang:** C#
- **Capabilities:** MCP bridge letting AI assistants inspect scenes, manage assets, edit scripts, and automate tasks in the Unity Editor.
- **Architectural Assessment:** Demonstrates the value of typed, explicit scene/asset inspection endpoints over blind file edits.
- **Decision:** **Study Only.** Informs `DAEDALUS` human/agent-readable JSON asset specifications (`ForestSpec`, `CreatureSpec`, `DioramaSpec`).

### 04 — `ChiR24/Unreal_mcp` (EngineWire)
- **Original URL:** `https://t.co/N5DaFWgHkk` → `https://github.com/ChiR24/Unreal_mcp`
- **Revision:** `e2cef09126bf` (`dev`, 2026-12-30) · **Stars:** 1,193 · **License:** MIT · **Primary Lang:** C++
- **Capabilities:** MCP server + Unreal Editor plugin covering levels, Blueprints, UI, materials, and visual effects for UE 5.0–5.9.
- **Architectural Assessment:** Highlights separating rendering/material inspection commands from destructive mutations.
- **Decision:** **Study Only.** No UE5 dependency; informs `DAEDALUS` headless generation and structured validation outputs.

### 05 — `genex-games/genex-desktop`
- **Original URL:** `https://t.co/5GH2W0h6Nf` → `https://github.com/genex-games/genex-desktop`
- **Revision:** `26d6e8d9a924` (`dev`, 2026-12-30) · **Stars:** 1,031 · **License:** MIT · **Primary Lang:** TypeScript
- **Capabilities:** Open-source desktop app integrating AI assistants (including local models) to build and play across multiple engines.
- **Architectural Assessment:** Heavy TypeScript/desktop shell incompatible with EIDOLITH's zero-dep Rust core and mobile-first runtime footprint.
- **Decision:** **Study Only.** Implement visual/behavioral regression verification natively inside `eidolith-prometheus::argus`.

### 06 — `ahujasid/mcp-for-blender`
- **Original URL:** `https://github.com/ahujasid/mcp-for-blender`
- **Revision:** `b4b723bbe1f2` (`main`, 2026-12-29) · **Stars:** 42,523 · **License:** **GPL-3.0** · **Primary Lang:** Python
- **Capabilities:** Community Blender plugin enabling LLM-driven 3D scene construction, material assignment, lighting, and rendering.
- **IP & Licensing Firewall:** **GPL-3.0 copyleft is incompatible with direct incorporation into Apache-2.0 EIDOLITH source or distributed SDKs.** Also requires an external Blender installation and is not deterministically self-contained in a Rust build graph.
- **Decision:** **Zero code copied; reject inclusion.** Strictly permitted as an external concept for programmatic 3D authoring. Operation Prometheus builds an original, pure-Rust, zero-dependency headless 3D→2D baking pipeline (**MORPHOS + ICONOGRAPH**).

### 07 — `microsoft/TRELLIS` & `microsoft/TRELLIS.2`
- **Original URL:** `https://t.co/OBCFaOXHyb` → `https://github.com/microsoft/TRELLIS` (and successor `TRELLIS.2`)
- **Revisions:** `TRELLIS` `193e0502b5cb` (2026-10-27, 14,756 stars); `TRELLIS.2` `75fbf0183001` (2026-06-05, 14,222 stars) · **License:** MIT · **Primary Lang:** Python
- **Capabilities:** Image-to-3D generation using Structured 3D Latents (SLAT) and, in TRELLIS.2 (4B parameters), a "field-free" sparse voxel representation (**O-Voxel**) encoding complex arbitrary topologies and full PBR attributes.
- **Mathematical Principles Adapted:** Sparse volumetric surface encoding carrying coupled PBR attributes (albedo, normal, roughness, metallic, emission) decoupled from fixed UV atlases.
- **Limitations for EIDOLITH:** 4B-parameter neural inference is non-deterministic across hardware/CUDA versions, requires heavy desktop VRAM, and cannot run on phones or inside a zero-dependency Rust build.
- **Decision:** **Adapt mathematical representation only.** Implement training-free, deterministic SDF/voxel evaluation with coupled PBR attributes in `eidolith-prometheus::morphos` + `iconograph` (extending `eidolith-cosmogenesis-3d` concepts).

### 08 — `VAST-AI-Research/UniRig`
- **Original URL:** `https://t.co/vWih7xB1hT` → `https://github.com/VAST-AI-Research/UniRig`
- **Revision:** `6793c6640ff0` (`main`, 2026-06-04) · **Stars:** 3,067 · **License:** MIT · **Primary Lang:** Python (SIGGRAPH 2025)
- **Capabilities:** Unified skeleton-tree construction and skinning weight prediction across diverse articulated shapes (humanoid, quadruped, creature, object).
- **Mathematical Principles:** Hierarchical tree representation with explicit parent indices, rest-pose local transforms, and smooth proximity-based influence weighting.
- **Decision:** **Adapt concept, build natively.** Implement deterministic procedural skeletons, analytical 2-bone IK, FABRIK chains, spring secondary motion, and world-space foot pinning directly in `eidolith-prometheus::anima` — zero ML runtime needed.

### 09 — `Tencent-Hunyuan/HY-Motion-1.0`
- **Original URL:** `https://t.co/02DpHf5adI` → `https://github.com/Tencent-Hunyuan/HY-Motion-1.0`
- **Revision:** `c71ea6c694d8` (`master`, 2026-11-13) · **Stars:** 2,932 · **License:** **Custom — Tencent HY-Motion 1.0 Community License Agreement (2025-12-30)** · **Primary Lang:** Python
- **Critical License Discovery:** Verified directly from `License.txt`:
  > *"THIS LICENSE AGREEMENT DOES NOT APPLY IN THE EUROPEAN UNION, UNITED KINGDOM AND SOUTH KOREA AND IS EXPRESSLY LIMITED TO THE TERRITORY, AS DEFINED BELOW."*
  Also imposes Model Derivative / Output restrictions and an Acceptable Use Policy. This is **non-OSI, territorially restricted, and incompatible with EIDOLITH's Apache-2.0 global distribution.**
- **Technical Fit:** Human-focused 3D motion generation requiring heavy GPU inference; poorly suited to fantastical nonhuman subterranean creatures or mobile runtime.
- **Decision:** **REJECT incorporation and model usage.** Build original deterministic multi-anatomy procedural locomotion + world-space contact pinning in `ANIMA`.

### 10 — `jaisurya-dev-art/rigby2d`
- **Original URL:** `https://github.com/jaisurya-dev-art/rigby2d`
- **Revision:** `60bbd6a07085` (`develop`, 2026-12-28) · **Stars:** 824 · **License:** **Apache-2.0** · **Primary Lang:** JavaScript (includes Rust runtime export & MCP server)
- **Capabilities:** Open-source 2D skeletal animation editor supporting mesh deformation, IK, physics, lip-sync from audio, JSON/`.skel` export, and multiple engine runtimes including Rust.
- **Architectural Compatibility:** Apache-2.0 matches EIDOLITH. Its explicit artist-first stance ("no generative AI"), socket/attachment model, and JSON manifest export align directly with Chimera Foundry Atelier's handoff contract.
- **Decision:** **Compatible Reference.** Use as a design benchmark for `ANIMA` / `ICONOGRAPH` JSON manifests, logical pixel sockets, and future 2D skeletal runtime integration.

### 11 — `RodZill4/material-maker`
- **Original URL:** `https://github.com/RodZill4/material-maker`
- **Revision:** `bc8ed144edba` (`master`, 2026-12-24) · **Stars:** 6,870 · **License:** **MIT** · **Primary Lang:** GDScript (Godot-based)
- **Capabilities:** Graph-based procedural PBR material authoring (fractal/Worley noise, domain warping, erosion, SDF patterns, normal/height/roughness derivation).
- **Architectural Fit:** Clean MIT license; Godot runtime dependency itself is unnecessary for EIDOLITH.
- **Decision:** **Adapt mathematical principles natively.** Build `eidolith-prometheus::chroma` in pure safe Rust, adding two capabilities directly relevant to EIDOLITH: (1) deterministic 2D **Gray-Scott reaction-diffusion** for organic/corrupted surfaces, and (2) **physical modal acoustic properties** coupled to every material ID.

### 12 — `ACE-Music/ACE-Step` & `ACE-Music/ACE-Step-1.5`
- **Original URL:** `https://t.co/jaxfQ1Yycf` → `https://github.com/ACE-Music/ACE-Step` (and `ACE-Step-1.5`)
- **Revisions:** `ACE-Step` `2571b814cadf` (Apache-2.0, 5,358 stars); `ACE-Step-1.5` `2e59c9d00d62` (MIT code license, 16,993 stars; 2026-12-14) · **Primary Lang:** Python
- **Capabilities:** Open-source local generative music foundation models running on CUDA/Metal/CPU.
- **Risk Assessment:** While repo code is MIT/Apache-2.0, large pretrained music weights carry heavy storage/VRAM footprints and separate training-data provenance considerations; unsuitable for deterministic seed-only reconstruction on mobile.
- **Decision:** **Offline production reference only (not adopted in engine).** Build deterministic procedural ambient beds, pentatonic crystal motifs, and modal physical audio natively in `eidolith-prometheus::sonora` on top of EIDOLITH's existing `resonance_acoustics`.

### 13 — `chr15m/jsfxr`
- **Original URL:** `https://github.com/chr15m/jsfxr`
- **Revision:** `b7b6aa27d62f` (`master`, 2026-05-05) · **Stars:** 592 · **License:** **Unlicense** · **Primary Lang:** JavaScript
- **Capabilities:** Classic compact procedural sound-effect synthesis: waveforms (square/saw/sine/noise), frequency slides, vibrato, ADSR envelopes, LP/HP filters, and seeded randomization.
- **IP & Compatibility:** Public domain dedication (Unlicense); pure mathematical algorithms ideal for zero-dep Rust.
- **Decision:** **Adapt math natively.** Combine `jsfxr`-style oscillator/filter SFX synthesis with a 5-mode **physical modal resonance bank** in `SONORA`, routed through EIDOLITH's terrain-occluded `AcousticPath` and `BusMixer`.

### 14 — `hexgrad/kokoro` (`Kokoro-82M`)
- **Original URL:** `https://github.com/hexgrad/kokoro`
- **Revision:** `dfb907a02bba` (`main`, 2025-08-06) · **Stars:** 11,241 · **License:** **Apache-2.0** (code + open weights per README) · **Primary Lang:** JavaScript/Python (`pip install kokoro`, `espeak-ng`)
- **Capabilities:** Lightweight 82M-parameter open-weight TTS model capable of fast offline speech synthesis.
- **Dependency/Licensing Notes:** Requires Python + PyTorch + `espeak-ng` (note `espeak-ng` itself is GPL-3.0, so never bundle it into Apache-2.0 runtime binaries — keep strictly offline if used for human-language dialogue).
- **Decision:** **Optional offline dialogue tool only.** For zero-weight runtime & creature vocalizations, `SONORA` implements an original pure-Rust **dual-formant resonant vocal tract synthesizer** (no weights, no `espeak-ng`, 100% Apache-2.0 deterministic).

---

## Independent Licensing Guardrails Enforced
1. **Zero GPL-3.0 code or assets** (`mcp-for-blender`, `espeak-ng`) enter EIDOLITH source, build graphs, or SDK outputs.
2. **Zero territorially restricted / non-OSI models** (`HY-Motion-1.0`) enter EIDOLITH workflows.
3. **Zero external Rust crate dependencies** added to `engine/eidolith` or `engine/eidolith-prometheus`.
4. All Prometheus modules are authored as clean, original `#![forbid(unsafe_code)]` Rust under `Apache-2.0`.
