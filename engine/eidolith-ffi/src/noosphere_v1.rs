//! Versioned C ABI for EIDOLITH v0.5.0 NOOSPHERE subsystems.
#![deny(unsafe_op_in_unsafe_fn)]

use eidolith::biosphere_v2::{BioBoundary, BiosphereCell, BiosphereWorld};
use eidolith::cortex::{
    ActivationKind, AgentHandle, ControllerMode, CortexRuntime, NetworkDescriptor, TemplateHandle,
};
use eidolith::hereditas::{recombine_v1, ProbabilityQ16, ReproductionKey, TraitRule};
use eidolith::hyperion::{EntityId, FidelityTier, HyperionConfig, HyperionWorld};
use eidolith::mnemosyne::{
    pack_noosphere_checkpoint, restore_memory_store_transactional, MemoryBudgetConfig, MemoryStore,
    ENCP_SCHEMA_NOOSPHERE, SECTION_KIND_AGENT_MEMORY,
};
use eidolith::noosphere_checkpoint::{Checkpoint, Limits};
use eidolith::synapse::inspect_agent;
use std::panic::{catch_unwind, AssertUnwindSafe};

pub const EIDOLITH_NOOSPHERE_ABI_VERSION: u32 = 1;
const ERR_OK: i32 = 0;
const ERR_NULL: i32 = -1;
const ERR_BAD_ARG: i32 = -2;
const ERR_FULL: i32 = -3;
const ERR_BUFFER_TOO_SMALL: i32 = -4;
const ERR_CORRUPT: i32 = -5;
const ERR_PANIC: i32 = -6;

const DEFAULT_INPUTS: usize = 4;
const DEFAULT_HIDDEN: usize = 8;
const DEFAULT_OUTPUTS: usize = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EidolithNoosphereConfigV1 {
    pub abi_version: u32,
    pub struct_size: u32,
    pub world_seed: u64,
    pub world_width: i32,
    pub world_height: i32,
    pub max_agents: u32,
    pub max_resident_regions: u32,
    pub max_dirty_bio_chunks: u32,
    pub _reserved: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EidolithNoosphereStatsV1 {
    pub abi_version: u32,
    pub struct_size: u32,
    pub tick: u64,
    pub state_hash: u64,
    pub live_agents: u32,
    pub resident_regions: u32,
    pub dirty_bio_chunks: u32,
    pub full_entities: u32,
    pub reduced_entities: u32,
    pub dormant_entities: u32,
    pub aggregated_pop_estimate: u64,
    pub expected_water_mass: i64,
    pub tracked_total_bytes: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EidolithSampledEdgeV1 {
    pub layer: u8,
    pub _pad: u8,
    pub src: u16,
    pub dst: u16,
    pub _pad2: u16,
    pub base_weight: f32,
    pub delta_weight: f32,
}

pub struct EidolithNoosphereHandle {
    world_seed: u64,
    cortex: CortexRuntime,
    template: TemplateHandle,
    hyperion: HyperionWorld,
    mnemosyne: MemoryStore,
    biosphere: BiosphereWorld,
}

#[no_mangle]
pub extern "C" fn eidolith_noosphere_abi_version_v1() -> u32 {
    EIDOLITH_NOOSPHERE_ABI_VERSION
}

/// # Safety
/// `config` must be null or point to a valid initialized `EidolithNoosphereConfigV1`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_noosphere_create_v1(
    config: *const EidolithNoosphereConfigV1,
) -> *mut EidolithNoosphereHandle {
    if config.is_null() {
        return std::ptr::null_mut();
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: caller guarantees valid config pointer.
        let cfg = unsafe { &*config };
        if cfg.abi_version != EIDOLITH_NOOSPHERE_ABI_VERSION
            || (cfg.struct_size as usize) < std::mem::size_of::<EidolithNoosphereConfigV1>()
            || cfg.world_width <= 0
            || cfg.world_height <= 0
            || cfg.max_agents == 0
            || cfg.max_resident_regions == 0
        {
            return std::ptr::null_mut();
        }
        let max_agents = (cfg.max_agents as usize).clamp(1, 16_384);
        let max_regions = (cfg.max_resident_regions as usize).clamp(1, 4_096);
        let max_dirty = (cfg.max_dirty_bio_chunks as usize).clamp(1, 256);

        let desc = match NetworkDescriptor::dense_seeded(
            0x4E4F_4F31,
            DEFAULT_INPUTS,
            DEFAULT_HIDDEN,
            DEFAULT_OUTPUTS,
            true,
            ActivationKind::Tanh,
            ActivationKind::Tanh,
            cfg.world_seed,
            0.25,
        ) {
            Ok(d) => d,
            Err(_) => return std::ptr::null_mut(),
        };
        let mut cortex = CortexRuntime::new(cfg.world_seed, max_agents);
        let template = match cortex.register_template(&desc) {
            Ok(t) => t,
            Err(_) => return std::ptr::null_mut(),
        };
        let hyp_cfg = HyperionConfig {
            world_width: cfg.world_width.clamp(16, 4096),
            world_height: cfg.world_height.clamp(16, 4096),
            min_x: 0,
            min_y: 0,
            boundary: eidolith::hyperion::BoundaryPolicy::Clamp,
            max_resident_regions: max_regions,
            max_memory_bytes: 128 * 1024 * 1024,
            max_mailbox_per_region: 256,
            max_regions_per_tick: max_regions.min(64),
            allow_aggregation: true,
        };
        let hyperion = match HyperionWorld::new(hyp_cfg) {
            Ok(w) => w,
            Err(_) => return std::ptr::null_mut(),
        };
        let mnemosyne = MemoryStore::new(MemoryBudgetConfig::compact());
        let biosphere = BiosphereWorld::new(
            cfg.world_seed,
            cfg.world_width,
            cfg.world_height,
            BioBoundary::Closed,
            max_regions,
            max_dirty,
        );
        Box::into_raw(Box::new(EidolithNoosphereHandle {
            world_seed: cfg.world_seed,
            cortex,
            template,
            hyperion,
            mnemosyne,
            biosphere,
        }))
    }));
    res.unwrap_or(std::ptr::null_mut())
}

/// # Safety
/// `handle` must be null or a live pointer returned by `eidolith_noosphere_create_v1`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_noosphere_destroy_v1(handle: *mut EidolithNoosphereHandle) {
    if handle.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: caller transfers unique ownership of handle.
        drop(unsafe { Box::from_raw(handle) });
    }));
}

/// # Safety
/// `handle`, `out_slot_index`, and `out_slot_gen` must be valid when non-null.
#[no_mangle]
pub unsafe extern "C" fn eidolith_noosphere_spawn_agent_v1(
    handle: *mut EidolithNoosphereHandle,
    stable_id: u64,
    x: i32,
    y: i32,
    allocate_plasticity: u8,
    out_slot_index: *mut u32,
    out_slot_gen: *mut u32,
) -> i32 {
    if handle.is_null() || out_slot_index.is_null() || out_slot_gen.is_null() {
        return ERR_NULL;
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        let h = unsafe { &mut *handle };
        let mode = if allocate_plasticity != 0 {
            ControllerMode::ActiveLearning
        } else {
            ControllerMode::FrozenInference
        };
        let ah = match h.cortex.create_agent(
            h.template,
            stable_id,
            mode,
            allocate_plasticity != 0,
            h.world_seed,
            0.02,
        ) {
            Ok(a) => a,
            Err(_) => return ERR_FULL,
        };
        if h.hyperion
            .spawn_entity(EntityId(stable_id), x, y, 100, 1, FidelityTier::Full)
            .is_err()
        {
            let _ = h.cortex.destroy_agent(ah);
            return ERR_FULL;
        }
        let _ = h.mnemosyne.ensure_agent(stable_id);
        unsafe {
            *out_slot_index = ah.index;
            *out_slot_gen = ah.generation;
        }
        ERR_OK
    }));
    res.unwrap_or(ERR_PANIC)
}

/// # Safety
/// `handle` must be a live pointer returned by `eidolith_noosphere_create_v1`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_noosphere_step_v1(handle: *mut EidolithNoosphereHandle) -> i32 {
    if handle.is_null() {
        return ERR_NULL;
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        let h = unsafe { &mut *handle };
        h.biosphere.step_tick();
        if h.hyperion.step_tick().is_err() {
            return ERR_CORRUPT;
        }
        ERR_OK
    }));
    res.unwrap_or(ERR_PANIC)
}

/// # Safety
/// Pointers must be valid for the specified lengths.
#[no_mangle]
pub unsafe extern "C" fn eidolith_noosphere_infer_agent_v1(
    handle: *mut EidolithNoosphereHandle,
    slot_index: u32,
    slot_gen: u32,
    inputs: *const f32,
    input_len: usize,
    out_scores: *mut f32,
    score_cap: usize,
    out_selected_action: *mut u32,
) -> i32 {
    if handle.is_null() || inputs.is_null() || out_scores.is_null() || out_selected_action.is_null() {
        return ERR_NULL;
    }
    if input_len != DEFAULT_INPUTS || score_cap < DEFAULT_OUTPUTS {
        return ERR_BAD_ARG;
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        let h = unsafe { &mut *handle };
        let inp = unsafe { std::slice::from_raw_parts(inputs, input_len) };
        let ah = AgentHandle { world_id: h.world_seed, index: slot_index, generation: slot_gen };
        if h.cortex.observe_snapshot(ah, inp).is_err() {
            return ERR_BAD_ARG;
        }
        let prop = match h.cortex.infer_single(ah, h.hyperion.tick(), &[true; DEFAULT_OUTPUTS]) {
            Ok(p) => p,
            Err(_) => return ERR_BAD_ARG,
        };
        let out = unsafe { std::slice::from_raw_parts_mut(out_scores, DEFAULT_OUTPUTS) };
        out.copy_from_slice(&prop.scores);
        unsafe { *out_selected_action = prop.selected_action as u32 };
        ERR_OK
    }));
    res.unwrap_or(ERR_PANIC)
}

/// # Safety
/// `handle` must be live and valid.
#[no_mangle]
pub unsafe extern "C" fn eidolith_noosphere_learn_agent_v1(
    handle: *mut EidolithNoosphereHandle,
    slot_index: u32,
    slot_gen: u32,
    executed_action: u32,
    reward: f32,
) -> i32 {
    if handle.is_null() {
        return ERR_NULL;
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        let h = unsafe { &mut *handle };
        let ah = AgentHandle { world_id: h.world_seed, index: slot_index, generation: slot_gen };
        if h.cortex
            .record_outcome(ah, executed_action as usize, reward, h.hyperion.tick())
            .is_err()
        {
            return ERR_BAD_ARG;
        }
        if h.cortex.apply_learning_budgeted(ah, h.hyperion.tick()).is_err() {
            return ERR_BAD_ARG;
        }
        ERR_OK
    }));
    res.unwrap_or(ERR_PANIC)
}

/// # Safety
/// `parent_a`, `parent_b`, and `out_child` must be valid for `count` elements.
#[no_mangle]
pub unsafe extern "C" fn eidolith_noosphere_recombine_traits_v1(
    world_seed: u64,
    birth_ordinal: u64,
    parent_a: *const u16,
    parent_b: *const u16,
    count: usize,
    out_child: *mut u16,
) -> i32 {
    if parent_a.is_null() || parent_b.is_null() || out_child.is_null() {
        return ERR_NULL;
    }
    if count != 4 {
        return ERR_BAD_ARG;
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        let a_s = unsafe { std::slice::from_raw_parts(parent_a, 4) };
        let b_s = unsafe { std::slice::from_raw_parts(parent_b, 4) };
        let a = [a_s[0], a_s[1], a_s[2], a_s[3]];
        let b = [b_s[0], b_s[1], b_s[2], b_s[3]];
        let rule = TraitRule {
            min: 0,
            max: u16::MAX,
            inherit_a: ProbabilityQ16::HALF,
            mutation: ProbabilityQ16::from_raw(8192).unwrap(),
            max_delta: 64,
        };
        let off = match recombine_v1(
            &a,
            &b,
            &[rule; 4],
            ReproductionKey { world_seed, birth_ordinal },
        ) {
            Ok(o) => o,
            Err(_) => return ERR_BAD_ARG,
        };
        let out = unsafe { std::slice::from_raw_parts_mut(out_child, 4) };
        out.copy_from_slice(&off.values);
        ERR_OK
    }));
    res.unwrap_or(ERR_PANIC)
}

/// # Safety
/// `handle` must be live and valid.
#[no_mangle]
pub unsafe extern "C" fn eidolith_noosphere_set_water_v1(
    handle: *mut EidolithNoosphereHandle,
    x: i32,
    y: i32,
    elevation: i16,
    water: u16,
) -> i32 {
    if handle.is_null() {
        return ERR_NULL;
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        let h = unsafe { &mut *handle };
        if h.biosphere.set_cell(x, y, BiosphereCell { elevation, water, ..Default::default() }) {
            ERR_OK
        } else {
            ERR_FULL
        }
    }));
    res.unwrap_or(ERR_PANIC)
}

/// # Safety
/// `handle` and `out_stats` must be valid.
#[no_mangle]
pub unsafe extern "C" fn eidolith_noosphere_stats_v1(
    handle: *const EidolithNoosphereHandle,
    out_stats: *mut EidolithNoosphereStatsV1,
) -> i32 {
    if handle.is_null() || out_stats.is_null() {
        return ERR_NULL;
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        let h = unsafe { &*handle };
        let out = unsafe { &mut *out_stats };
        let bd = h.hyperion.tier_breakdown();
        let hash = h.hyperion.state_hash()
            ^ h.cortex.state_hash().rotate_left(13)
            ^ h.mnemosyne.state_hash().rotate_left(29)
            ^ h.biosphere.state_hash().rotate_left(41);
        *out = EidolithNoosphereStatsV1 {
            abi_version: EIDOLITH_NOOSPHERE_ABI_VERSION,
            struct_size: std::mem::size_of::<EidolithNoosphereStatsV1>() as u32,
            tick: h.hyperion.tick(),
            state_hash: hash,
            live_agents: h.cortex.live_agents() as u32,
            resident_regions: h.hyperion.resident_region_count() as u32,
            dirty_bio_chunks: h.biosphere.dirty_chunks() as u32,
            full_entities: bd.full_entities as u32,
            reduced_entities: bd.reduced_entities as u32,
            dormant_entities: bd.dormant_entities as u32,
            aggregated_pop_estimate: bd.aggregated_population_estimate,
            expected_water_mass: h.biosphere.ledger.expected_water(),
            tracked_total_bytes: (h.cortex.tracked_memory_bytes()
                + h.hyperion.tracked_memory_bytes()
                + h.mnemosyne.tracked_bytes()
                + h.biosphere.tracked_bytes()) as u64,
        };
        ERR_OK
    }));
    res.unwrap_or(ERR_PANIC)
}

/// # Safety
/// Capacity-query API: pass `out_edges = null` to query required count in `*out_len`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_noosphere_inspect_edges_v1(
    handle: *const EidolithNoosphereHandle,
    slot_index: u32,
    slot_gen: u32,
    out_edges: *mut EidolithSampledEdgeV1,
    edge_cap: usize,
    out_len: *mut usize,
) -> i32 {
    if handle.is_null() || out_len.is_null() {
        return ERR_NULL;
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        let h = unsafe { &*handle };
        let ah = AgentHandle { world_id: h.world_seed, index: slot_index, generation: slot_gen };
        let snap = match inspect_agent(
            &h.cortex, h.template, ah, h.hyperion.tick(), 128, Some(&h.mnemosyne), None,
        ) {
            Ok(s) => s,
            Err(_) => return ERR_BAD_ARG,
        };
        unsafe { *out_len = snap.sampled_edges.len() };
        if out_edges.is_null() {
            return ERR_OK;
        }
        if edge_cap < snap.sampled_edges.len() {
            return ERR_BUFFER_TOO_SMALL;
        }
        let dst = unsafe { std::slice::from_raw_parts_mut(out_edges, snap.sampled_edges.len()) };
        for (d, e) in dst.iter_mut().zip(&snap.sampled_edges) {
            *d = EidolithSampledEdgeV1 {
                layer: e.layer,
                _pad: 0,
                src: e.src,
                dst: e.dst,
                _pad2: 0,
                base_weight: e.base_weight,
                delta_weight: e.delta_weight,
            };
        }
        ERR_OK
    }));
    res.unwrap_or(ERR_PANIC)
}

/// # Safety
/// Capacity-query API: pass `out_bytes = null` to query required byte count in `*out_len`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_noosphere_encode_checkpoint_v1(
    handle: *const EidolithNoosphereHandle,
    out_bytes: *mut u8,
    byte_cap: usize,
    out_len: *mut usize,
) -> i32 {
    if handle.is_null() || out_len.is_null() {
        return ERR_NULL;
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        let h = unsafe { &*handle };
        let bytes = match pack_noosphere_checkpoint(
            h.world_seed, h.hyperion.tick(), &h.mnemosyne, &[], &[],
        ) {
            Ok(b) => b,
            Err(_) => return ERR_CORRUPT,
        };
        unsafe { *out_len = bytes.len() };
        if out_bytes.is_null() {
            return ERR_OK;
        }
        if byte_cap < bytes.len() {
            return ERR_BUFFER_TOO_SMALL;
        }
        let dst = unsafe { std::slice::from_raw_parts_mut(out_bytes, bytes.len()) };
        dst.copy_from_slice(&bytes);
        ERR_OK
    }));
    res.unwrap_or(ERR_PANIC)
}

/// # Safety
/// `handle` and `bytes` must be valid for `byte_len` bytes. Live state is untouched on error.
#[no_mangle]
pub unsafe extern "C" fn eidolith_noosphere_restore_checkpoint_v1(
    handle: *mut EidolithNoosphereHandle,
    bytes: *const u8,
    byte_len: usize,
) -> i32 {
    if handle.is_null() || bytes.is_null() {
        return ERR_NULL;
    }
    if byte_len == 0 || byte_len > Limits::HARD.bytes {
        return ERR_BAD_ARG;
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        let h = unsafe { &mut *handle };
        let raw = unsafe { std::slice::from_raw_parts(bytes, byte_len) };
        let ck = match Checkpoint::open(raw, ENCP_SCHEMA_NOOSPHERE, Limits::HARD) {
            Ok(c) => c,
            Err(_) => return ERR_CORRUPT,
        };
        let Some(mem_sec) = ck.sections().find(|s| s.key.kind == SECTION_KIND_AGENT_MEMORY && s.key.shard == 0) else {
            return ERR_CORRUPT;
        };
        if restore_memory_store_transactional(&mut h.mnemosyne, mem_sec.bytes).is_err() {
            return ERR_CORRUPT;
        }
        ERR_OK
    }));
    res.unwrap_or(ERR_PANIC)
}
