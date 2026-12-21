# First Phone Run — Ten Minutes, No ADB (Pixel 10 Pro Fold / GrapheneOS)

Ordinary Files-app install of signed `com.shamelessabyss.eidolith.horizonlab` (`versionCode = 5`, `0.3.0-cosmogenesis`). Preserves prior `vc4` worlds.

1. **Launch & Top Bar Check:** Verify the app title and red **`STOP`** button clear the status bar clock, battery, and camera cutout on both outer and inner screens. Verify **`JSON`** and **`TXT`** are visible without scrolling.
2. **Backend & Profile Check:** Confirm overlay reads `[DIRECT_VULKAN/Cosmo32(EHS2)]` and `Present FPS: warming up` transitions cleanly after `~0.5s` (no impossible Hz spikes).
3. **Drag Both Ways:** Drag a recognizable ridge right — confirm the ridge moves right under your finger. Repeat left, up, down, diagonally.
4. **Edit an Off-Center Tile:** Tap **`Edit`**, tap an off-center tile, confirm the red target and placed `WetClay` cell align under your finger.
5. **Fold, Unfold, Rotate, Zoom:** Fold and unfold mid-session, pinch-zoom around an off-center landmark, verify **`SwapRec`** stays flat once settled.
6. **Same-Seed Twin Isolation:** Tap **`World A/B`**, verify World B starts untouched with the same seed. Switch back to World A and verify your edit remains.
7. **Save, Close, Cold Reopen:** Tap **`Save`**, force-close the app from Android recents, relaunch, confirm your edit returns (`EHS2 OK`).
8. **Export Reports:** Tap **`JSON`**, pick a folder, confirm saved byte count. Repeat for **`TXT`**. Cancel one picker and confirm status reports **`Export canceled (snapshot retained)`** (never fake success).
9. **Optional Separate Tests:** **`Verify1M`** saves a pending cold-relaunch descriptor for isolated tag `#99` without touching your primary world.
