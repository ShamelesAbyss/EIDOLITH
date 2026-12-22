//! Opt-in Cosmogenesis C ABI v4 (`--features cosmogenesis-v4`).
//! Preserves WorldForge v1 and Horizon v2 completely untouched.

use eidolith::worldforge::cosmogenesis::descriptor::{size_from_u8, ModifierFlags, WorldDescriptor};
use eidolith::worldforge::cosmogenesis::materials::CosmoMatter;
use eidolith::worldforge::cosmogenesis::pipeline::{sample_cosmo_matter, PassInspector};
use eidolith::worldforge::cosmogenesis::plan::WorldPlan;
use eidolith::worldforge::cosmogenesis::{AlchemyConfig, AlchemySolver, FineCell};
use eidolith::worldforge::overdrive::{FlightEvent, FlightRecorder, RevisionedViewCache, ViewCacheKey};
use eidolith_horizon::cosmo_store::{CosmoStore, CosmoWorldState};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::CStr;
use std::os::raw::c_char;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::Instant;

pub const COSMO_V4_ABI_VERSION: u32 = 4;
pub const COSMO_OK: i32 = 0;
pub const COSMO_ERR_INVALID_INPUT: i32 = -1;
pub const COSMO_ERR_BAD_VERSION: i32 = -2;
pub const COSMO_ERR_BAD_DESCRIPTOR: i32 = -3;
pub const COSMO_ERR_OUT_OF_BOUNDS: i32 = -4;
pub const COSMO_ERR_SHORT_BUFFER: i32 = -5;
pub const COSMO_ERR_IO: i32 = -6;
pub const COSMO_ERR_PANIC: i32 = -7;

#[repr(C)]
pub struct EidolithCosmoDescV4 {
    pub struct_size: u32,
    pub abi_version: u32,
    pub size_index: u32,
    pub modifiers: u32,
    pub seed: i64,
    pub world_id: [u8; 16],
}

#[repr(C)]
pub struct EidolithCosmoPlanSummaryV4 {
    pub struct_size: u32,
    pub abi_version: u32,
    pub fingerprint: u64,
    pub width: i32,
    pub height: i32,
    pub sea_y: i32,
    pub spawn_x: i32,
    pub spawn_y: i32,
    pub region_count: u32,
    pub fault_count: u32,
    pub reservoir_count: u32,
    pub tunnel_count: u32,
    pub structures_accepted: u32,
    pub structures_rejected: u32,
    pub plan_bytes: u32,
    pub capabilities: u32,
}

#[repr(C)]
pub struct EidolithCosmoCellV4 {
    pub matter: u8,
    pub family: u8,
    pub void_kind: u8,
    pub habitat: u8,
    pub surface_y: i32,
    pub fault_offset_y: i32,
    pub heat: u16,
    pub moisture: u16,
    pub on_shell_band: u8,
    pub inside_reservoir: u8,
    pub reserved: u16,
}

pub struct EidolithCosmoSessionV4 {
    plan: WorldPlan,
    world_id: [u8; 16],
    edits: BTreeMap<(i32, i32), u8>,
    solver: AlchemySolver,
    revision: u64,
    view_cache: RefCell<Option<RevisionedViewCache>>,
    flight_recorder: RefCell<FlightRecorder>,
    frame_counter: RefCell<u64>,
}

impl EidolithCosmoSessionV4 {
    fn effective_matter(&self, x: i32, y: i32) -> u8 {
        if let Some(&m) = self.edits.get(&(x, y)) {
            return m;
        }
        let sc = self.solver.get_cell(x, y);
        if sc.matter != CosmoMatter::Air {
            return sc.matter as u8;
        }
        sample_cosmo_matter(&self.plan, x, y) as u8
    }
}

fn guard(f: impl FnOnce() -> i32) -> i32 {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(COSMO_ERR_PANIC)
}

/// # Safety
/// `desc` and `out_session` must be valid non-null aligned pointers for the call duration.
#[no_mangle]
pub unsafe extern "C" fn eidolith_cosmo_v4_open(
    desc: *const EidolithCosmoDescV4,
    out_session: *mut *mut EidolithCosmoSessionV4,
) -> i32 {
    unsafe { guard(|| {
        if desc.is_null() || out_session.is_null() {
            return COSMO_ERR_INVALID_INPUT;
        }
        let d = &*desc;
        if d.struct_size as usize != std::mem::size_of::<EidolithCosmoDescV4>()
            || d.abi_version != COSMO_V4_ABI_VERSION
        {
            return COSMO_ERR_BAD_VERSION;
        }
        if d.world_id == [0u8; 16] {
            return COSMO_ERR_BAD_DESCRIPTOR;
        }
        let Some(size) = size_from_u8(d.size_index as u8) else {
            return COSMO_ERR_BAD_DESCRIPTOR;
        };
        let mods = ModifierFlags(d.modifiers);
        if !mods.is_valid() {
            return COSMO_ERR_BAD_DESCRIPTOR;
        }
        let wd = WorldDescriptor::new(size, d.seed, mods);
        let plan = WorldPlan::build(wd);
        let session = Box::new(EidolithCosmoSessionV4 {
            plan,
            world_id: d.world_id,
            edits: BTreeMap::new(),
            solver: AlchemySolver::new(AlchemyConfig::default()),
            revision: 0,
            view_cache: RefCell::new(None),
            flight_recorder: RefCell::new(FlightRecorder::new(64, 100_000)),
            frame_counter: RefCell::new(0),
        });
        *out_session = Box::into_raw(session);
        COSMO_OK
    }) }
}

/// # Safety
/// `session` must be null or a live handle returned by `eidolith_cosmo_v4_open`, closed exactly once.
#[no_mangle]
pub unsafe extern "C" fn eidolith_cosmo_v4_close(session: *mut EidolithCosmoSessionV4) -> i32 {
    unsafe { guard(|| {
        if session.is_null() {
            return COSMO_ERR_INVALID_INPUT;
        }
        drop(Box::from_raw(session));
        COSMO_OK
    }) }
}

/// # Safety
/// `session` and `out_summary` must be valid aligned pointers with single-owner thread access.
#[no_mangle]
pub unsafe extern "C" fn eidolith_cosmo_v4_plan_summary(
    session: *const EidolithCosmoSessionV4,
    out_summary: *mut EidolithCosmoPlanSummaryV4,
) -> i32 {
    unsafe { guard(|| {
        if session.is_null() || out_summary.is_null() {
            return COSMO_ERR_INVALID_INPUT;
        }
        let s = &*session;
        let p = &s.plan;
        let o = &mut *out_summary;
        o.struct_size = std::mem::size_of::<EidolithCosmoPlanSummaryV4>() as u32;
        o.abi_version = COSMO_V4_ABI_VERSION;
        o.fingerprint = p.fingerprint;
        o.width = p.width;
        o.height = p.height;
        o.sea_y = p.sea_y;
        o.spawn_x = p.spawn_x;
        o.spawn_y = p.spawn_y;
        o.region_count = p.regions.len() as u32;
        o.fault_count = p.faults.len() as u32;
        o.reservoir_count = p.reservoirs.len() as u32;
        o.tunnel_count = p.tunnels.len() as u32;
        o.structures_accepted = p.reservations.iter().filter(|r| r.accepted).count() as u32;
        o.structures_rejected = p.reservations.iter().filter(|r| !r.accepted).count() as u32;
        o.plan_bytes = p.estimated_bytes() as u32;
        o.capabilities = 0x1F; // 35_PASSES | ALCHEMY | RIGID_BODIES | EHS2_ATOMIC | OPEN_FRONTIER
        COSMO_OK
    }) }
}

/// # Safety
/// `session` and `out_cell` must be valid aligned pointers with single-owner thread access.
#[no_mangle]
pub unsafe extern "C" fn eidolith_cosmo_v4_sample_cell(
    session: *const EidolithCosmoSessionV4,
    x: i32,
    y: i32,
    out_cell: *mut EidolithCosmoCellV4,
) -> i32 {
    unsafe { guard(|| {
        if session.is_null() || out_cell.is_null() {
            return COSMO_ERR_INVALID_INPUT;
        }
        let s = &*session;
        let Some(dec) = s.plan.explain_cell(x, y) else {
            return COSMO_ERR_OUT_OF_BOUNDS;
        };
        let eff = s.effective_matter(x, y);
        *out_cell = EidolithCosmoCellV4 {
            matter: eff,
            family: dec.family as u8,
            void_kind: dec.void_kind as u8,
            habitat: dec.habitat as u8,
            surface_y: dec.final_surface_y,
            fault_offset_y: dec.fault_offset_y,
            heat: dec.heat,
            moisture: dec.moisture,
            on_shell_band: if dec.on_shell_band { 1 } else { 0 },
            inside_reservoir: if dec.inside_reservoir { 1 } else { 0 },
            reserved: 0,
        };
        COSMO_OK
    }) }
}

/// # Safety
/// `session` must be valid and `out_matter` must be writable for `out_cap` bytes without aliasing.
#[no_mangle]
pub unsafe extern "C" fn eidolith_cosmo_v4_sample_rect_matter(
    session: *const EidolithCosmoSessionV4,
    left: i32,
    top: i32,
    width: u32,
    height: u32,
    out_matter: *mut u8,
    out_cap: usize,
) -> i32 {
    unsafe { guard(|| {
        if session.is_null() || out_matter.is_null() {
            return COSMO_ERR_INVALID_INPUT;
        }
        let Some(total) = (width as usize).checked_mul(height as usize) else {
            return COSMO_ERR_INVALID_INPUT;
        };
        if out_cap < total {
            return COSMO_ERR_SHORT_BUFFER;
        }
        let s = &*session;
        let t0 = Instant::now();
        let dst = std::slice::from_raw_parts_mut(out_matter, total);
        let w = width as usize;
        let h = height as usize;
        let mut vc_opt = s.view_cache.borrow_mut();
        let needs_new = match vc_opt.as_ref() {
            Some(vc) => vc.width != w || vc.height != h,
            None => true,
        };
        if needs_new {
            *vc_opt = Some(RevisionedViewCache::new(w, h));
        }
        if let Some(vc) = vc_opt.as_mut() {
            let key = ViewCacheKey {
                world_id: s.world_id,
                session_gen: 1,
                content_rev: s.revision,
            };
            vc.update(key, left, top, |x, y| {
                if s.plan.descriptor.contains(x, y) {
                    s.effective_matter(x, y)
                } else {
                    255
                }
            });
            dst.copy_from_slice(vc.cells());
        }
        let mut fc = s.frame_counter.borrow_mut();
        *fc = fc.saturating_add(1);
        s.flight_recorder.borrow_mut().record(FlightEvent {
            frame_id: *fc,
            world_tag: u32::from(s.world_id[15]),
            session_gen: 1,
            frame_us: t0.elapsed().as_micros() as u64,
            gpu_us: 0,
            bytes_uploaded: total as u64,
            draw_or_dispatch_count: 1,
            missing_tiles: 0,
            swapchain_recreations: 0,
        });
        COSMO_OK
    }) }
}

/// # Safety
/// `session` must be a valid mutable handle accessed exclusively from its owner thread.
#[no_mangle]
pub unsafe extern "C" fn eidolith_cosmo_v4_edit_tile(
    session: *mut EidolithCosmoSessionV4,
    x: i32,
    y: i32,
    cosmo_matter: u8,
) -> i32 {
    unsafe { guard(|| {
        if session.is_null() {
            return COSMO_ERR_INVALID_INPUT;
        }
        let s = &mut *session;
        if !s.plan.descriptor.contains(x, y) {
            return COSMO_ERR_OUT_OF_BOUNDS;
        }
        let Some(cm) = CosmoMatter::from_u8(cosmo_matter) else {
            return COSMO_ERR_INVALID_INPUT;
        };
        if cm == CosmoMatter::Bedrock {
            return COSMO_ERR_INVALID_INPUT;
        }
        s.edits.insert((x, y), cosmo_matter);
        s.solver.set_cell(x, y, FineCell::new(cm), true);
        s.revision = s.revision.saturating_add(1);
        COSMO_OK
    }) }
}

/// # Safety
/// `session` must be valid; any non-null output pointers must be aligned and writable.
#[no_mangle]
pub unsafe extern "C" fn eidolith_cosmo_v4_sim_step(
    session: *mut EidolithCosmoSessionV4,
    ticks: u32,
    out_sim_tick: *mut u64,
    out_moves: *mut u32,
    out_reactions: *mut u32,
) -> i32 {
    unsafe { guard(|| {
        if session.is_null() {
            return COSMO_ERR_INVALID_INPUT;
        }
        let s = &mut *session;
        let capped = ticks.min(64);
        let mut moves = 0u32;
        let mut reacts = 0u32;
        for _ in 0..capped {
            let rep = s.solver.step();
            moves = moves.saturating_add(rep.moves_committed);
            reacts = reacts.saturating_add(rep.reactions_committed);
        }
        if !out_sim_tick.is_null() {
            *out_sim_tick = s.solver.tick;
        }
        if !out_moves.is_null() {
            *out_moves = moves;
        }
        if !out_reactions.is_null() {
            *out_reactions = reacts;
        }
        COSMO_OK
    }) }
}

/// # Safety
/// `session` must be valid and `dir_utf8` must be a valid NUL-terminated UTF-8 C string.
#[no_mangle]
pub unsafe extern "C" fn eidolith_cosmo_v4_save_ehs2(
    session: *const EidolithCosmoSessionV4,
    dir_utf8: *const c_char,
) -> i32 {
    unsafe { guard(|| {
        if session.is_null() || dir_utf8.is_null() {
            return COSMO_ERR_INVALID_INPUT;
        }
        let Ok(dir) = CStr::from_ptr(dir_utf8).to_str() else {
            return COSMO_ERR_INVALID_INPUT;
        };
        let s = &*session;
        let Ok(store) = CosmoStore::open(dir) else {
            return COSMO_ERR_IO;
        };
        let mut st = CosmoWorldState::new(s.plan.descriptor, s.world_id);
        st.revision = s.revision;
        st.sim_tick = s.solver.tick;
        st.tile_edits = s.edits.clone();
        if store.commit(&st).is_err() {
            return COSMO_ERR_IO;
        }
        COSMO_OK
    }) }
}

/// # Safety
/// `session` must be valid and `dir_utf8` must be a valid NUL-terminated UTF-8 C string.
#[no_mangle]
pub unsafe extern "C" fn eidolith_cosmo_v4_load_ehs2(
    session: *mut EidolithCosmoSessionV4,
    dir_utf8: *const c_char,
) -> i32 {
    unsafe { guard(|| {
        if session.is_null() || dir_utf8.is_null() {
            return COSMO_ERR_INVALID_INPUT;
        }
        let Ok(dir) = CStr::from_ptr(dir_utf8).to_str() else {
            return COSMO_ERR_INVALID_INPUT;
        };
        let Ok(store) = CosmoStore::open(dir) else {
            return COSMO_ERR_IO;
        };
        let Ok(st) = store.load_current() else {
            return COSMO_ERR_IO;
        };
        let s = &mut *session;
        if st.world_id != s.world_id || st.descriptor.fingerprint() != s.plan.fingerprint {
            return COSMO_ERR_BAD_DESCRIPTOR;
        }
        s.edits = st.tile_edits;
        s.revision = st.revision;
        s.solver.tick = st.sim_tick;
        s.view_cache.borrow_mut().take();
        COSMO_OK
    }) }
}

/// # Safety
/// `session` and `out_digest` must be valid; `out_halo_radius` may be null.
#[no_mangle]
pub unsafe extern "C" fn eidolith_cosmo_v4_pass_digest(
    session: *const EidolithCosmoSessionV4,
    x: i32,
    y: i32,
    pass_index: u32,
    out_digest: *mut u64,
    out_halo_radius: *mut u32,
) -> i32 {
    unsafe { guard(|| {
        if session.is_null() || out_digest.is_null() || pass_index >= 35 {
            return COSMO_ERR_INVALID_INPUT;
        }
        let s = &*session;
        let digests = PassInspector::inspect_rect(&s.plan, x, y, 16, 16);
        let d = digests[pass_index as usize];
        *out_digest = d.digest;
        if !out_halo_radius.is_null() {
            *out_halo_radius = d.halo_radius;
        }
        COSMO_OK
    }) }
}

/// # Safety
/// `session` must be valid; non-null output pointers must be aligned and writable.
#[no_mangle]
pub unsafe extern "C" fn eidolith_cosmo_v4_trace_acoustics(
    session: *const EidolithCosmoSessionV4,
    src_x: i32,
    src_y: i32,
    dst_x: i32,
    dst_y: i32,
    out_occlusion_milli: *mut u32,
    out_enclosure_milli: *mut u32,
    out_occluded_tiles: *mut u32,
) -> i32 {
    unsafe { guard(|| {
        if session.is_null() {
            return COSMO_ERR_INVALID_INPUT;
        }
        let s = &*session;
        let path = eidolith::resonance_acoustics::trace_acoustic_path(
            src_x,
            src_y,
            dst_x,
            dst_y,
            |x, y| {
                if s.plan.descriptor.contains(x, y) {
                    CosmoMatter::from_u8(s.effective_matter(x, y)).unwrap_or(CosmoMatter::Air)
                } else {
                    CosmoMatter::Air
                }
            },
        );
        if !out_occlusion_milli.is_null() {
            *out_occlusion_milli = (path.occlusion_gain * 1000.0).round() as u32;
        }
        if !out_enclosure_milli.is_null() {
            *out_enclosure_milli = (path.enclosure * 1000.0).round() as u32;
        }
        if !out_occluded_tiles.is_null() {
            *out_occluded_tiles = path.occluded_tiles;
        }
        COSMO_OK
    }) }
}
