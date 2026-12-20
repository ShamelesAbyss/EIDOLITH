//! Vesperwake compatibility extension to the reusable runtime.

use super::*;
use crate::vesper_world::{BellView, BELL_QUIET, BELL_STAGGERED, BELL_TELLS, MINE_MINED, PLACE_READY};

impl EidolithRuntime {
    /// Access authoritative VesperWorld state (read-only).
    pub fn vesper(&self) -> &VesperWorld {
        &self.vesper
    }

    /// Start a new authoritative VesperWorld expedition on `seed` with a fresh session ID.
    pub fn vesper_begin(&mut self, seed: i64) -> u64 {
        let next_sid = self.world_session_id.saturating_add(1).max(1);
        self.world_session_id = next_sid;
        self.last_edit_event_id = 0;
        self.vesper_authoritative = true;
        self.vesper = VesperWorld::begin(seed, next_sid);
        self.vesper.qa_force_reject_edits = self.qa_force_reject_edits;
        self.audio_channel
            .set_listener(self.vesper.x as f32, self.vesper.y as f32, 24.0);
        next_sid
    }

    /// Decode and adopt a saved `VSPR` v1/v2/v3 world as the single Rust authority.
    pub fn vesper_decode(&mut self, bytes: &[u8]) -> Result<u64, &'static str> {
        let next_sid = self.world_session_id.saturating_add(1).max(1);
        let mut decoded = VesperWorld::decode_save(bytes, next_sid)?;
        decoded.qa_force_reject_edits = self.qa_force_reject_edits;
        self.world_session_id = next_sid;
        self.last_edit_event_id = 0;
        self.vesper_authoritative = true;
        self.vesper = decoded;
        self.audio_channel
            .set_listener(self.vesper.x as f32, self.vesper.y as f32, 24.0);
        Ok(next_sid)
    }

    /// Encode the authoritative Rust VesperWorld to `VSPR` v3 bytes.
    pub fn vesper_encode(&self) -> Vec<u8> {
        self.vesper.encode_save()
    }

    /// Advance the authoritative VesperWorld tick (movement, collision, gravity, clock, rain regrowth).
    pub fn vesper_step_tick(&mut self, move_axis: f64, jump_pressed: bool) -> (f64, f64, f64, i64, i64, i32) {
        self.vesper.step_tick(move_axis, jump_pressed);
        self.player.anchor = WorldTileCoord::new(self.vesper.x.floor() as i64, self.vesper.y.floor() as i64);
        self.audio_channel
            .set_listener(self.vesper.x as f32, self.vesper.y as f32, 24.0);
        let flags = i32::from(self.vesper.is_grounded())
            | (i32::from(self.vesper.jump_held) << 1)
            | (i32::from(self.vesper.grounded_last_tick) << 2);
        (
            self.vesper.x,
            self.vesper.y,
            self.vesper.vy,
            self.vesper.clock_ticks,
            self.vesper.terrain_epoch,
            flags,
        )
    }

    /// Authoritative mining work tick; emits RESONANCE MiningImpact strictly on commit.
    pub fn vesper_work_mine(&mut self, session_id: u64, event_id: u64, tx: i32, ty: i32) -> i32 {
        let res = self.vesper.work_mine(session_id, event_id, tx, ty);
        if res == MINE_MINED {
            self.tile_edits_applied = self.tile_edits_applied.saturating_add(1);
            let dx = tx as f32 - self.vesper.x as f32;
            let dy = ty as f32 - self.vesper.y as f32;
            self.play_gameplay_sound(SoundId::MiningImpact, 6, 0.85, dx, dy);
        }
        res
    }

    /// Authoritative placement; emits RESONANCE Placement strictly on commit.
    pub fn vesper_place(&mut self, session_id: u64, event_id: u64, tx: i32, ty: i32, tile: u8) -> i32 {
        let res = self.vesper.place(session_id, event_id, tx, ty, tile);
        if res == PLACE_READY {
            self.tile_edits_applied = self.tile_edits_applied.saturating_add(1);
            let dx = tx as f32 - self.vesper.x as f32;
            let dy = ty as f32 - self.vesper.y as f32;
            self.play_gameplay_sound(SoundId::Placement, 6, 0.80, dx, dy);
        }
        res
    }

    pub fn vesper_craft(&mut self, recipe_id: u32, amount: i32) -> bool {
        let ok = self.vesper.craft(recipe_id, amount);
        if ok {
            self.play_gameplay_sound(SoundId::Craft, 5, 0.75, 0.0, 0.0);
        }
        ok
    }

    pub fn vesper_craft_pick(&mut self) -> bool {
        let ok = self.vesper.craft_mossbound_pick();
        if ok {
            self.play_gameplay_sound(SoundId::Craft, 6, 0.85, 0.0, 0.0);
        }
        ok
    }

    pub fn vesper_build_camp(&mut self, x0: i32, y0: i32) -> bool {
        let ok = self.vesper.build_camp(x0, y0);
        if ok {
            self.play_gameplay_sound(SoundId::Placement, 6, 0.85, x0 as f32 - self.vesper.x as f32, y0 as f32 - self.vesper.y as f32);
        }
        ok
    }

    pub fn vesper_build_switchback(&mut self, x0: i32, y0: i32, dir: i32) -> bool {
        let ok = self.vesper.build_switchback(x0, y0, dir);
        if ok {
            self.play_gameplay_sound(SoundId::Placement, 6, 0.85, x0 as f32 - self.vesper.x as f32, y0 as f32 - self.vesper.y as f32);
        }
        ok
    }

    pub fn vesper_pilot_cut(&mut self, tx: i32, ty: i32, dir: i32) -> bool {
        let ok = self.vesper.pilot_cut(tx, ty, dir);
        if ok {
            self.play_gameplay_sound(SoundId::MiningImpact, 6, 0.85, tx as f32 - self.vesper.x as f32, ty as f32 - self.vesper.y as f32);
        }
        ok
    }

    pub fn vesper_spend_lumen(&mut self) -> bool {
        self.vesper.spend_lumen_charge()
    }

    pub fn vesper_sample_viewport(&self, left: i32, top: i32, cols: usize, rows: usize, out: &mut [u8]) -> usize {
        self.vesper.sample_viewport(left, top, cols, rows, out)
    }

    pub fn vesper_bell_begin(&mut self, x: i32, y: i32, lamp_x: i32, warning_window: i32) -> bool {
        let ok = self.vesper.bell_begin(x, y, lamp_x, warning_window);
        if ok {
            self.play_gameplay_sound(SoundId::Bell, 7, 0.80, x as f32 - self.vesper.x as f32, y as f32 - self.vesper.y as f32);
        }
        ok
    }

    pub fn vesper_bell_tick(&mut self, guard_pressed: bool) -> BellView {
        let before = self.vesper.bell.view;
        let view = self.vesper.bell_tick(guard_pressed);
        if view.state != before.state {
            match view.state {
                BELL_STAGGERED => {
                    self.play_gameplay_sound(SoundId::Echo, 7, 0.85, 0.0, 0.0);
                }
                BELL_QUIET => {
                    self.play_gameplay_sound(SoundId::WayYouMade, 8, 0.90, 0.0, 0.0);
                }
                _ => {}
            }
        } else if view.state == BELL_TELLS && view.guard_window && !before.guard_window {
            self.play_gameplay_sound(SoundId::Bell, 7, 0.75, 0.0, 0.0);
        }
        view
    }

    pub fn vesper_bell_cancel(&mut self) {
        self.vesper.bell_cancel();
    }
}
