# NOOSPHERE Architecture (EIDOLITH v0.5.0)

`NOOSPHERE` extends EIDOLITH from `v0.4.0 LEVIATHAN` with six coordinated, zero-dependency, pure safe-Rust (`#![forbid(unsafe_code)]`) subsystems:

```text
                HOST / GAME RULES / CONTENT
          (configure, sense, propose, validate, commit)
                           |
      HYPERION — 8-phase scheduler, worker pool, entities, regions
           |                        |                     |
        CORTEX                 BIOSPHERE II       LEVIATHAN core
   (adaptive neural)      (elevation + side-view) (physics/combat/eco)
           |                        |                     |
       MNEMOSYNE               HEREDITAS          WorldForge / ELT1
  (memory + ENCP/MNM1)   (genomes + lineages)    (region storage)
           \______________________/_______________________/
                                  |
                               SYNAPSE
                    (read-only snapshots & packets)
                                  |
                  LUMEN II / C11-C++17 SDK / Android
```

## Non-Negotiable Invariants
- Zero external crates and `#![forbid(unsafe_code)]` in `engine/eidolith`.
- MSRV `1.70+`, Rust 2021 edition, deterministic CPU reference execution.
- 100% additive preservation of LEVIATHAN (`v0.4.0`) modules, codecs (`EK2V2`, `ELT1`, `BLGT`, `EWRG`), C ABIs (`worldforge_v1`, `frame_v1`, `engine_v2`, `runtime_v2`, `horizon_v2`, `cosmogenesis_v4`, `leviathan_v1`), and PR #10 Phase 1 primitives (`noosphere_neural`, `noosphere_learning`, `agent_budget`, `noosphere_checkpoint`, `noosphere_telemetry`, `hereditas` v1, `cataclysm::frontier::resident`).
- Rendering and cameras never mutate or advance authoritative simulation state.
