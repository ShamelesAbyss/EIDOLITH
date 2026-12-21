# EIDOLITH / WorldForge VII — OVERDRIVE Ledger

Durable qualification record for **WorldForge VII — Overdrive**, cleanly stacked on verified **WorldForge VI Closeout** (`16680599fc2a2ba5d548c7d02d236edd7c7c2aae`, PR [#6](https://github.com/ShamelesAbyss/EIDOLITH/pull/6)).

## Branch & Environment Provenance

| Item | Value |
|---|---|
| VI closeout branch / PR | `feat/worldforge-vi-cosmogenesis` @ `16680599fc2a2ba5d548c7d02d236edd7c7c2aae` (PR [#6](https://github.com/ShamelesAbyss/EIDOLITH/pull/6)) |
| VII Overdrive branch | `feat/worldforge-vii-overdrive` (`D:\eidolith-wf7\wt`) |
| Out-of-tree targets | `D:\eidolith-wf7\{cargo-target,cargo-android,cargo-linux,evidence,stores,sdk-packages,apk}` |
| Build host | Windows 11 Home (26H2) x86_64, i9-14900HX, 32 GiB RAM, **NVIDIA GeForce RTX 4070 Laptop GPU (Vulkan 1.4.351)** |
| Untouched repos | Vesperwake (Astra), Chimera Foundry (Aliyah), EIDOLITH-Diagnostics, `main` (`cfee2f8`), `feat/worldforge-v-two-games` (`652f849`) |

## Key VI Discrepancies Found & Fixed in `1668059`

1. **PR #6 CI `host` Clippy failure:** 10 missing `# Safety` docs in `cosmogenesis_v4.rs` → fixed, `clippy --all-targets --all-features -- -D warnings` passes.
2. **Android `renderVulkanFrame` legacy projection:** Previously projected `CosmoMatter` (`0..=31`) down to legacy `0..=10` and allocated two fresh `std::vector`s per frame → added `renderCosmoVulkanFrame` + persistent reusable scratch buffers (`g_cosmo_mat_buf`, `g_rgba_buf`) + live `EHS2` `cosmo*` session JNI hooks.
3. **`horizon_vk_surface.cpp` fence deadlock & single semaphore reuse:** Resetting `fence` before a failed `vkQueueSubmit` risked infinite `vkWaitForFences` deadlock; single `sem_done` violated Khronos swapchain semaphore reuse → added `fence_in_flight` guard, bounded `250 ms` wait timeout, and `sem_done_per_image` vector.
4. **Monotonic clock rate spike guard:** Reset cadence window at session boundary, require `>= 500 ms` elapsed before showing rates (`warming up` until valid), count active stalls `> 100 ms` and `> 150 ms` separately, persist `last_completed_report.json/.txt` locally.

## WorldForge VII Overdrive — Measured Verification Results

| Requirement | Platform / Method | Exact Result | Status |
|---|---|---|---|
| **Desktop GPU Vulkan Compute Dispatch** | RTX 4070 (`vulkan-1.dll`, API `1.4.351`) | Dispatched real `cosmo_render.comp.spv`; readback verified `sentinel255=(255,0,255)`, `lava=1`, `shell=1`, `corrosive=1`, `cursor=1` (`DESKTOP_VULKAN_COMPUTE_DISPATCH_PASS`) | **VERIFIED** (desktop Vulkan) |
| **10,000,000 Distinct Host Edits** | Two separate OS processes (`verify_10m_overdrive`) | Write: `12,810.07 ms`, `20,195,988 B` (`2.02 B/edit`), `peak_mem=10,486,272 B` · Verify: `startup_files=3`, **`verified=10,000,000`**, **`mismatches=0`**, `sentinel_ok=true`, `5,641.25 ms` | **VERIFIED** (host) |
| **10,000-Seed Descriptor Survey** | `overdrive_10k_survey` (all 7 sizes + 16 mod combos + probes `10007`, `90011`, `8`, `40101`, `-71432969`, `20261220`) | `10,000/10,000` bounded, `max=12,752 B`, `left=5,022 / right=4,969`, `465.5 ms` | **VERIFIED** (plan-level; 1,000 coherence-sampled) |
| **Revisioned Strip-Scroll View Cache** | `overdrive_core` | Stationary no-op (0 regen), 1-tile pan exact parity, poison buffer safe, world-switch full rebuild | **VERIFIED** (host) |
| **Incremental RGB Lighting** | `overdrive_core` | Sky shaft occlusion, colored emitter add/remove clean clearing | **VERIFIED** (host) |
| **Active-Cell Queue Alchemy Solver** | `overdrive_core` | 500 sleeping rock skipped, steam pressure venting + cooling front, **`conservation_residual = 0`** | **VERIFIED** (host) |
| **Creature AI & Idempotent Ecology** | `overdrive_core` | Grazer flee, burrower stone reroute, Titan telegraph→commit→miss→recover, reload grants `0` duplicate growth | **VERIFIED** (host) |
| **The Broken Ridge Proof Expedition** | `overdrive_core` | Natural seed discovered + 3-sibling comparison (`untouched_control`, `direct_cut`, `braced_diversion`) | **VERIFIED** (host) |
| **Flight Recorder** | `overdrive_core` | Zero-alloc steady ring; latches pre-stall snapshot on `SevereStall` | **VERIFIED** (host) |
| **Isolated 3D Track (curved world + stale mesh ticket)** | `eidolith-cosmogenesis-3d` | Shared faces, normals, cross-brick edit, `curved_local_up_milli`, stale ticket rejection; excluded from Android 2D | **VERIFIED** (host) |
| **VI 1,800s Continuous Soak** | `cosmo_endurance_soak` (`D:\eidolith-wf6\evidence\vi_soak_1800s.json`) | **`1,800s` continuous (`30m03s`)**, **`147,056,847` cycles**, `p50=11 us`, `p95=16 us`, `p99=20 us`, **`max=51.305 ms`** (0 stalls > 100 ms!), `final_live_bytes=789,656 B` (`+1,560 B` vs 15s run!), `peak_bytes=789,656 B`, `durable_rev=6` | **VERIFIED** (host) |
| **VII 7,200s (2-hr) Endurance Run** | Host | Not yet executed within this interactive session window | **UNMEASURED** |
| **Signed QA APK + Private Drive Upload** | `eidolith-horizon-lab-qa.jks` (`5c7ef440...`) | Keystore present; password/env var not configured on host (never guessed or swapped) | **BLOCKED_EXTERNAL** |
| **Physical Pixel 10 Pro Fold (GrapheneOS)** | Touch-only route (`docs/first-phone-run.md`) | Requires owner device | **UNMEASURED** |
