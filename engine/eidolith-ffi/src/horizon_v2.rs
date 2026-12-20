//! Opt-in C ABI v2 exposing the `eidolith-horizon` streaming runtime.
//! Enabled only with `--features horizon-v2`. Leaves all v1 exports untouched.

use eidolith::chunk::Viewport;
use eidolith::genesis::Size;
use eidolith::worldforge::{Profile, WorldKey};
use eidolith_horizon::{
    matter_from_wire, CommitOutcome, EditCommand, EvictionPolicy, HorizonRuntime, MemoryBudget,
    PrefetchStrategy, RuntimeConfig, ViewLease,
};
use std::collections::BTreeMap;
use std::ffi::CStr;
use std::mem::{align_of, size_of};
use std::os::raw::c_char;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::{ptr, slice};

pub const ABI_VERSION: u32 = 2;
pub const OK: i32 = 0;
pub const ERR_INVALID_INPUT: i32 = -1;
pub const ERR_BAD_VERSION: i32 = -3;
pub const ERR_BAD_GENERATOR: i32 = -4;
pub const ERR_SHORT_BUFFER: i32 = -19;
pub const ERR_PANIC: i32 = -20;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EidolithHorizonBudgetV2 {
    pub struct_size: u32,
    pub abi_version: u32,
    pub total_bytes: u64,
    pub max_resident_chunks: u32,
    pub max_edit_pages: u32,
    pub max_dirty_bytes: u64,
    pub max_leases: u32,
    pub reserved: u32,
    pub max_in_flight_bytes: u64,
    pub max_ready_bytes: u64,
}

impl EidolithHorizonBudgetV2 {
    fn to_rust(self) -> Result<MemoryBudget, i32> {
        if (self.struct_size as usize) < size_of::<Self>() || self.abi_version != ABI_VERSION {
            return Err(ERR_BAD_VERSION);
        }
        Ok(MemoryBudget {
            total_bytes: usize::try_from(self.total_bytes).map_err(|_| ERR_INVALID_INPUT)?,
            max_resident_chunks: self.max_resident_chunks as usize,
            max_edit_pages: self.max_edit_pages as usize,
            max_dirty_bytes: usize::try_from(self.max_dirty_bytes).map_err(|_| ERR_INVALID_INPUT)?,
            max_leases: self.max_leases as usize,
            max_in_flight_bytes: usize::try_from(self.max_in_flight_bytes)
                .map_err(|_| ERR_INVALID_INPUT)?,
            max_ready_bytes: usize::try_from(self.max_ready_bytes).map_err(|_| ERR_INVALID_INPUT)?,
        })
    }
}

#[repr(C)]
pub struct EidolithHorizonOpenDescV2 {
    pub struct_size: u32,
    pub abi_version: u32,
    pub profile: u32,
    pub size_index: u32,
    pub seed: i64,
    pub world_id: [u8; 16],
    pub worker_count: u32,
    pub prefetch_rings: u32,
    pub eviction_policy: u32,
    pub prefetch_strategy: u32,
    pub recover_stale_lock: u32,
    pub max_history: u32,
    pub store_root_utf8: *const c_char,
    pub budget: EidolithHorizonBudgetV2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EidolithHorizonRectV2 {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl EidolithHorizonRectV2 {
    fn view(self) -> Viewport {
        Viewport {
            left: self.left,
            top: self.top,
            right: self.right,
            bottom: self.bottom,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EidolithHorizonEditV2 {
    pub x: i32,
    pub y: i32,
    pub material: u8,
    pub reserved: [u8; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EidolithHorizonViewHeaderV2 {
    pub struct_size: u32,
    pub abi_version: u32,
    pub session_gen: u64,
    pub request_epoch: u64,
    pub visible_revision: u64,
    pub durable_revision: u64,
    pub width: u32,
    pub height: u32,
    pub available_tiles: u32,
    pub total_tiles: u32,
    pub required_bytes: u32,
    pub reserved: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EidolithHorizonStatsV2 {
    pub struct_size: u32,
    pub abi_version: u32,
    pub session_gen: u64,
    pub epoch: u64,
    pub accepted_revision: u64,
    pub visible_revision: u64,
    pub durable_revision: u64,
    pub total_durable_edits: u64,
    pub files_opened: u64,
    pub bytes_written: u64,
    pub bytes_read: u64,
    pub peak_mem_bytes: u64,
    pub live_mem_bytes: u64,
    pub resident_chunks: u32,
    pub cached_edit_pages: u32,
    pub dirty_edit_pages: u32,
    pub active_leases: u32,
    pub queue_depth: u32,
    pub reserved: u32,
}

pub struct EidolithHorizonV2 {
    rt: HorizonRuntime,
    leases: BTreeMap<u64, ViewLease>,
    next_lease: u64,
}

fn shield(f: impl FnOnce() -> i32) -> i32 {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(ERR_PANIC)
}

fn is_aligned<T>(p: *const T) -> bool {
    !p.is_null() && p.align_offset(align_of::<T>()) == 0
}

fn is_aligned_mut<T>(p: *mut T) -> bool {
    !p.is_null() && p.align_offset(align_of::<T>()) == 0
}

/// # Safety
/// `desc` must point to an initialized, aligned descriptor with a live UTF-8
/// `store_root_utf8` C string. `out_handle` must be aligned and writable.
#[no_mangle]
pub unsafe extern "C" fn eidolith_horizon_v2_open(
    desc: *const EidolithHorizonOpenDescV2,
    out_handle: *mut *mut EidolithHorizonV2,
) -> i32 {
    if !is_aligned(desc) || !is_aligned_mut(out_handle) {
        return ERR_INVALID_INPUT;
    }
    shield(|| {
        // SAFETY: caller guarantees `desc` is valid and initialized for this call.
        let d = unsafe { &*desc };
        if (d.struct_size as usize) < size_of::<EidolithHorizonOpenDescV2>()
            || d.abi_version != ABI_VERSION
        {
            return ERR_BAD_VERSION;
        }
        if d.store_root_utf8.is_null() {
            return ERR_INVALID_INPUT;
        }
        let profile = match d.profile {
            1 => Profile::Classic,
            2 => Profile::Continental,
            _ => return ERR_BAD_GENERATOR,
        };
        let Some(&size) = Size::ALL.get(d.size_index as usize) else {
            return ERR_INVALID_INPUT;
        };
        let budget = match d.budget.to_rust() {
            Ok(b) => b,
            Err(code) => return code,
        };
        if d.worker_count > 16 || d.prefetch_rings > 4 {
            return ERR_INVALID_INPUT;
        }
        // SAFETY: caller guarantees null-terminated UTF-8 string.
        let Ok(root_str) = (unsafe { CStr::from_ptr(d.store_root_utf8) }).to_str() else {
            return ERR_INVALID_INPUT;
        };
        let world = WorldKey {
            id: d.world_id,
            seed: d.seed,
            size,
        };
        let cfg = RuntimeConfig {
            budget,
            worker_count: d.worker_count as usize,
            max_queue: 64,
            max_completed: 64,
            prefetch_rings: d.prefetch_rings as u8,
            eviction_policy: if d.eviction_policy == 1 {
                EvictionPolicy::SegmentedLru
            } else {
                EvictionPolicy::Lru
            },
            prefetch_strategy: if d.prefetch_strategy == 1 {
                PrefetchStrategy::LeadingEdgeVelocity
            } else {
                PrefetchStrategy::SymmetricHalo
            },
            max_history_revisions: (d.max_history as usize).min(8),
        };
        let rt = match HorizonRuntime::open_with_backend(
            root_str,
            world,
            profile,
            cfg,
            std::sync::Arc::new(eidolith_horizon::FsBackend::new()),
            d.recover_stale_lock != 0,
        ) {
            Ok(r) => r,
            Err(e) => return e.abi_code(),
        };
        let boxed = Box::new(EidolithHorizonV2 {
            rt,
            leases: BTreeMap::new(),
            next_lease: 1,
        });
        // SAFETY: out_handle was checked non-null and aligned.
        unsafe { *out_handle = Box::into_raw(boxed) };
        OK
    })
}

/// # Safety
/// `handle` must be a unique live handle returned by `open`. Do not reuse after return.
#[no_mangle]
pub unsafe extern "C" fn eidolith_horizon_v2_close_durable(handle: *mut EidolithHorizonV2) -> i32 {
    if !is_aligned_mut(handle) {
        return ERR_INVALID_INPUT;
    }
    shield(|| {
        // SAFETY: caller transfers unique ownership of live handle.
        let mut h = unsafe { Box::from_raw(handle) };
        match h.rt.close_durable() {
            Ok(_) => OK,
            Err(e) => {
                // Re-box? No — caller must not reuse handle; close_discard ensures clean lock release.
                let code = e.abi_code();
                let _ = h.rt.close_discard();
                code
            }
        }
    })
}

/// # Safety
/// `handle` must be a unique live handle returned by `open`. Do not reuse after return.
#[no_mangle]
pub unsafe extern "C" fn eidolith_horizon_v2_close_discard(handle: *mut EidolithHorizonV2) -> i32 {
    if !is_aligned_mut(handle) {
        return ERR_INVALID_INPUT;
    }
    shield(|| {
        // SAFETY: caller transfers unique ownership of live handle.
        let mut h = unsafe { Box::from_raw(handle) };
        h.rt.close_discard().map_or_else(|e| e.abi_code(), |()| OK)
    })
}

/// # Safety
/// `handle` must be live and exclusively accessed on its owner thread.
#[no_mangle]
pub unsafe extern "C" fn eidolith_horizon_v2_retarget(
    handle: *mut EidolithHorizonV2,
    rect: EidolithHorizonRectV2,
    out_dispatched: *mut u32,
) -> i32 {
    if !is_aligned_mut(handle) {
        return ERR_INVALID_INPUT;
    }
    shield(|| {
        // SAFETY: live exclusive handle.
        let h = unsafe { &mut *handle };
        match h.rt.retarget_view(rect.view()) {
            Ok(n) => {
                if is_aligned_mut(out_dispatched) {
                    // SAFETY: checked non-null and aligned.
                    unsafe { *out_dispatched = n.min(u32::MAX as usize) as u32 };
                }
                OK
            }
            Err(e) => e.abi_code(),
        }
    })
}

/// # Safety
/// `handle` must be live and exclusively accessed on its owner thread.
#[no_mangle]
pub unsafe extern "C" fn eidolith_horizon_v2_poll(
    handle: *mut EidolithHorizonV2,
    max_items: u32,
    out_admitted: *mut u32,
) -> i32 {
    if !is_aligned_mut(handle) {
        return ERR_INVALID_INPUT;
    }
    shield(|| {
        // SAFETY: live exclusive handle.
        let h = unsafe { &mut *handle };
        match h.rt.poll_work(max_items as usize) {
            Ok(n) => {
                if is_aligned_mut(out_admitted) {
                    // SAFETY: checked non-null and aligned.
                    unsafe { *out_admitted = n.min(u32::MAX as usize) as u32 };
                }
                OK
            }
            Err(e) => e.abi_code(),
        }
    })
}

/// # Safety
/// `handle` and `out_header` must be valid, aligned, and disjoint. If `out_cells`
/// is non-null, it must be writable for `out_cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn eidolith_horizon_v2_acquire_view(
    handle: *mut EidolithHorizonV2,
    rect: EidolithHorizonRectV2,
    out_header: *mut EidolithHorizonViewHeaderV2,
    out_cells: *mut u8,
    out_cap: usize,
) -> i32 {
    if !is_aligned_mut(handle) || !is_aligned_mut(out_header) || (out_cells.is_null() && out_cap != 0)
    {
        return ERR_INVALID_INPUT;
    }
    shield(|| {
        // SAFETY: live exclusive handle.
        let h = unsafe { &mut *handle };
        let view = match h.rt.acquire_view(rect.view()) {
            Ok(v) => v,
            Err(e) => return e.abi_code(),
        };
        let req = match u32::try_from(view.cells.len()) {
            Ok(n) => n,
            Err(_) => return ERR_INVALID_INPUT,
        };
        let hdr = EidolithHorizonViewHeaderV2 {
            struct_size: size_of::<EidolithHorizonViewHeaderV2>() as u32,
            abi_version: ABI_VERSION,
            session_gen: view.session_gen,
            request_epoch: view.request_epoch,
            visible_revision: view.visible_revision,
            durable_revision: view.durable_revision,
            width: view.width,
            height: view.height,
            available_tiles: view.available_tiles as u32,
            total_tiles: view.total_tiles as u32,
            required_bytes: req,
            reserved: 0,
        };
        // SAFETY: out_header checked non-null and aligned.
        unsafe { *out_header = hdr };
        if out_cells.is_null() {
            return OK;
        }
        if out_cap < view.cells.len() {
            return ERR_SHORT_BUFFER;
        }
        // SAFETY: destination verified writable and disjoint from Rust-owned Vec.
        unsafe { ptr::copy_nonoverlapping(view.cells.as_ptr(), out_cells, view.cells.len()) };
        OK
    })
}

/// # Safety
/// `handle` and `out_lease_id` must be live and aligned.
#[no_mangle]
pub unsafe extern "C" fn eidolith_horizon_v2_acquire_lease(
    handle: *mut EidolithHorizonV2,
    rect: EidolithHorizonRectV2,
    out_lease_id: *mut u64,
) -> i32 {
    if !is_aligned_mut(handle) || !is_aligned_mut(out_lease_id) {
        return ERR_INVALID_INPUT;
    }
    shield(|| {
        // SAFETY: live exclusive handle.
        let h = unsafe { &mut *handle };
        match h.rt.acquire_lease(rect.view()) {
            Ok(lease) => {
                let id = h.next_lease;
                h.next_lease = h.next_lease.wrapping_add(1);
                h.leases.insert(id, lease);
                // SAFETY: checked non-null and aligned.
                unsafe { *out_lease_id = id };
                OK
            }
            Err(e) => e.abi_code(),
        }
    })
}

/// # Safety
/// `handle` must be live and exclusively accessed on its owner thread.
#[no_mangle]
pub unsafe extern "C" fn eidolith_horizon_v2_release_lease(
    handle: *mut EidolithHorizonV2,
    lease_id: u64,
) -> i32 {
    if !is_aligned_mut(handle) {
        return ERR_INVALID_INPUT;
    }
    shield(|| {
        // SAFETY: live exclusive handle.
        let h = unsafe { &mut *handle };
        let Some(lease) = h.leases.remove(&lease_id) else {
            return ERR_INVALID_INPUT;
        };
        if h.rt.release_lease(lease) {
            OK
        } else {
            ERR_INVALID_INPUT
        }
    })
}

/// # Safety
/// `handle` must be live; if `edit_count > 0`, `edits` must be aligned and live.
#[no_mangle]
pub unsafe extern "C" fn eidolith_horizon_v2_edit_batch(
    handle: *mut EidolithHorizonV2,
    edits: *const EidolithHorizonEditV2,
    edit_count: usize,
    out_accepted_rev: *mut u64,
    out_cells_changed: *mut u32,
) -> i32 {
    if !is_aligned_mut(handle) || (edit_count > 0 && !is_aligned(edits)) {
        return ERR_INVALID_INPUT;
    }
    if edit_count > 65_536 {
        return ERR_INVALID_INPUT;
    }
    shield(|| {
        // SAFETY: live exclusive handle.
        let h = unsafe { &mut *handle };
        let mut cmds = Vec::with_capacity(edit_count);
        if edit_count > 0 {
            // SAFETY: caller guarantees initialized array of edit_count entries.
            let slice_edits = unsafe { slice::from_raw_parts(edits, edit_count) };
            for e in slice_edits {
                let Ok(matter) = matter_from_wire(e.material) else {
                    return ERR_INVALID_INPUT;
                };
                cmds.push(EditCommand {
                    x: e.x,
                    y: e.y,
                    matter,
                    payload: None,
                });
            }
        }
        match h.rt.submit_edit_batch(&cmds) {
            Ok(receipt) => {
                if is_aligned_mut(out_accepted_rev) {
                    // SAFETY: checked non-null and aligned.
                    unsafe { *out_accepted_rev = receipt.accepted_revision };
                }
                if is_aligned_mut(out_cells_changed) {
                    // SAFETY: checked non-null and aligned.
                    unsafe { *out_cells_changed = receipt.cells_changed as u32 };
                }
                OK
            }
            Err(e) => e.abi_code(),
        }
    })
}

/// # Safety
/// `handle` must be live and exclusively accessed on its owner thread.
#[no_mangle]
pub unsafe extern "C" fn eidolith_horizon_v2_checkpoint(
    handle: *mut EidolithHorizonV2,
    out_durable_rev: *mut u64,
) -> i32 {
    if !is_aligned_mut(handle) {
        return ERR_INVALID_INPUT;
    }
    shield(|| {
        // SAFETY: live exclusive handle.
        let h = unsafe { &mut *handle };
        match h.rt.request_checkpoint() {
            Ok(CommitOutcome::Confirmed(r)) => {
                if is_aligned_mut(out_durable_rev) {
                    // SAFETY: checked non-null and aligned.
                    unsafe { *out_durable_rev = r.revision };
                }
                OK
            }
            Ok(CommitOutcome::AmbiguousReconcileNeeded { .. }) => -14,
            Err(e) => e.abi_code(),
        }
    })
}

/// # Safety
/// `handle` and `out_material` must be live and aligned.
#[no_mangle]
pub unsafe extern "C" fn eidolith_horizon_v2_sample(
    handle: *mut EidolithHorizonV2,
    x: i32,
    y: i32,
    out_material: *mut u8,
) -> i32 {
    if !is_aligned_mut(handle) || out_material.is_null() {
        return ERR_INVALID_INPUT;
    }
    shield(|| {
        // SAFETY: live exclusive handle.
        let h = unsafe { &mut *handle };
        match h.rt.sample_authoritative(x, y) {
            Ok(m) => {
                // SAFETY: checked non-null.
                unsafe { *out_material = m as u8 };
                OK
            }
            Err(e) => e.abi_code(),
        }
    })
}

/// # Safety
/// `handle` and `budget` must be live and aligned.
#[no_mangle]
pub unsafe extern "C" fn eidolith_horizon_v2_set_budget(
    handle: *mut EidolithHorizonV2,
    budget: *const EidolithHorizonBudgetV2,
) -> i32 {
    if !is_aligned_mut(handle) || !is_aligned(budget) {
        return ERR_INVALID_INPUT;
    }
    shield(|| {
        // SAFETY: valid aligned pointers.
        let b = match unsafe { *budget }.to_rust() {
            Ok(b) => b,
            Err(code) => return code,
        };
        let h = unsafe { &mut *handle };
        h.rt.set_budget(b).map_or_else(|e| e.abi_code(), |()| OK)
    })
}

/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn eidolith_horizon_v2_trim(
    handle: *mut EidolithHorizonV2,
    out_evicted: *mut u32,
) -> i32 {
    if !is_aligned_mut(handle) {
        return ERR_INVALID_INPUT;
    }
    shield(|| {
        // SAFETY: live exclusive handle.
        let h = unsafe { &mut *handle };
        match h.rt.trim_memory() {
            Ok(n) => {
                if is_aligned_mut(out_evicted) {
                    // SAFETY: checked non-null and aligned.
                    unsafe { *out_evicted = n as u32 };
                }
                OK
            }
            Err(e) => e.abi_code(),
        }
    })
}

/// # Safety
/// `handle` and `out_stats` must be live and aligned.
#[no_mangle]
pub unsafe extern "C" fn eidolith_horizon_v2_stats(
    handle: *const EidolithHorizonV2,
    out_stats: *mut EidolithHorizonStatsV2,
) -> i32 {
    if !is_aligned(handle) || !is_aligned_mut(out_stats) {
        return ERR_INVALID_INPUT;
    }
    shield(|| {
        // SAFETY: live handle.
        let s = unsafe { &*handle }.rt.stats();
        let out = EidolithHorizonStatsV2 {
            struct_size: size_of::<EidolithHorizonStatsV2>() as u32,
            abi_version: ABI_VERSION,
            session_gen: s.session_gen,
            epoch: s.epoch,
            accepted_revision: s.accepted_revision,
            visible_revision: s.visible_revision,
            durable_revision: s.durable_revision,
            total_durable_edits: s.total_durable_edits,
            files_opened: s.files_opened,
            bytes_written: s.bytes_written,
            bytes_read: s.bytes_read,
            peak_mem_bytes: s.memory.peak_total as u64,
            live_mem_bytes: s.memory.total_live() as u64,
            resident_chunks: s.resident_chunks as u32,
            cached_edit_pages: s.cached_edit_pages as u32,
            dirty_edit_pages: s.dirty_edit_pages as u32,
            active_leases: s.active_leases as u32,
            queue_depth: s.queue_depth as u32,
            reserved: 0,
        };
        // SAFETY: checked non-null and aligned.
        unsafe { *out_stats = out };
        OK
    })
}

#[no_mangle]
pub extern "C" fn eidolith_horizon_v2_is_retryable(status_code: i32) -> i32 {
    matches!(status_code, -6 | -7 | -12 | -14 | -15 | -18) as i32
}
