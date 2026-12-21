# EIDOLITH WorldForge VII (Overdrive) — Adoption Guide for Astra

Standalone, opt-in handoff readable without opening Vesperwake. **No changes were made in Vesperwake.**

## Immutable Pins

- **VI Closeout (PR #6):** `feat/worldforge-vi-cosmogenesis` @ `16680599fc2a2ba5d548c7d02d236edd7c7c2aae`
- **VII Overdrive (PR #7):** `feat/worldforge-vii-overdrive` (stacked directly on `1668059`)
- **Feature Flags:** `--features horizon-v2,cosmogenesis-v4` on `engine/eidolith-ffi`
- **Excluded on Android 2D:** Do NOT add `engine/eidolith-cosmogenesis-3d` (verified absent from `libeidolith_horizon_lab.so`).

## What Changed in VII (All Opt-In, Zero Breaking Changes)

New module `eidolith::worldforge::overdrive`:
- `RevisionedViewCache` — overlap-reusing strip-scroll cache keyed by `(world_id, session_gen, content_rev)` with fragmentation fallback.
- `LightingField` — sky access, colored RGB emitters, material absorption, clean emitter removal.
- `ActiveAlchemySolver` — `O(active_frontier)` simulation with gas-pocket pressure venting, cooling fronts, and exact `conservation_residual == 0`.
- `AiActor` — 5 locomotion classes (`Ground`, `Climb`, `Swim`, `Fly`, `Burrow`), LoS/noise memory, burrower rerouting, crowd anti-clumping, telegraph→commit→miss→recover.
- `EcologySim` — finite nutrients, drought/dormancy, reload-idempotent `advance_to(tick)`.
- `broken_ridge` — natural perched-reservoir discovery & 3-sibling proof (`untouched_control`, `direct_cut`, `braced_diversion`).
- `FlightRecorder` — zero-alloc ring buffer latching on `SevereStall`.

## Compatibility & Rollback

- `Classic (1)`, `Continental (2)`, `WorldForgeV1`, `Horizon v2`, and `EHS1` v1 are unchanged.
- VI `EHS2` readers and fixtures are unchanged.
- Rollback before adopting new worlds: simply omit `eidolith::worldforge::overdrive` and `--features cosmogenesis-v4`.
