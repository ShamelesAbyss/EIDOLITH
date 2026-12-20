//! Optional Vesperwake world, persistence and encounter compatibility symbols.

use super::*;

// ---------------------------------------------------------------------------
// Single-authority VesperWorld + BellTrial C ABI v2 exports
// ---------------------------------------------------------------------------

/// Start a new authoritative Rust VesperWorld expedition on `seed`. Returns session ID (>= 1).
///
/// # Safety
/// `handle` must be null or a live `EidolithRuntime` exclusively accessed by this call.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_begin_v2(handle: *mut EidolithRuntime, seed: i64) -> u64 {
    if handle.is_null() {
        return 0;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let rt = unsafe { &mut *handle };
        rt.vesper_begin(seed)
    }))
    .unwrap_or(0)
}

/// Decode a `VSPR` v1/v2/v3 save into the authoritative Rust VesperWorld. Returns session ID (>= 1) or 0 on failure.
///
/// # Safety
/// `handle` must be valid; `bytes` must be readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_decode_v2(
    handle: *mut EidolithRuntime,
    bytes: *const u8,
    len: usize,
) -> u64 {
    if handle.is_null() || bytes.is_null() || len == 0 {
        return 0;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let rt = unsafe { &mut *handle };
        let data = unsafe { slice::from_raw_parts(bytes, len) };
        rt.vesper_decode(data).unwrap_or(0)
    }))
    .unwrap_or(0)
}

/// Encode the authoritative Rust VesperWorld into `VSPR` v3 bytes. Returns byte length written or negative on error.
///
/// # Safety
/// `handle` must be valid; `out_buf` must be writable for `out_cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_encode_v2(
    handle: *mut EidolithRuntime,
    out_buf: *mut u8,
    out_cap: usize,
) -> i32 {
    if handle.is_null() || out_buf.is_null() || out_cap == 0 {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let rt = unsafe { &*handle };
        let encoded = rt.vesper_encode();
        if encoded.len() > out_cap {
            return -3;
        }
        unsafe {
            std::ptr::copy_nonoverlapping(encoded.as_ptr(), out_buf, encoded.len());
        }
        encoded.len() as i32
    }))
    .unwrap_or(-8)
}

/// Step one authoritative fixed tick in Rust VesperWorld.
/// Writes `[x, y, vy]` to `out_pose_3` and `[clock_ticks, terrain_epoch, flags]` to `out_meta_3`.
///
/// # Safety
/// `handle`, `out_pose_3`, and `out_meta_3` must be valid and non-aliasing.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_step_tick_v2(
    handle: *mut EidolithRuntime,
    move_axis: f64,
    jump_pressed: u8,
    out_pose_3: *mut f64,
    out_meta_3: *mut i64,
) -> i32 {
    if handle.is_null() || out_pose_3.is_null() || out_meta_3.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let rt = unsafe { &mut *handle };
        let (x, y, vy, ticks, epoch, flags) = rt.vesper_step_tick(move_axis, jump_pressed != 0);
        unsafe {
            *out_pose_3.add(0) = x;
            *out_pose_3.add(1) = y;
            *out_pose_3.add(2) = vy;
            *out_meta_3.add(0) = ticks;
            *out_meta_3.add(1) = epoch;
            *out_meta_3.add(2) = i64::from(flags);
        }
        flags
    }))
    .unwrap_or(-8)
}

/// Authoritative mining work tick in Rust. Returns `MineResult` ordinal.
///
/// # Safety
/// `handle` must be null or a live `EidolithRuntime`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_work_mine_v2(
    handle: *mut EidolithRuntime,
    session_id: u64,
    event_id: u64,
    tx: i32,
    ty: i32,
) -> i32 {
    if handle.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let rt = unsafe { &mut *handle };
        rt.vesper_work_mine(session_id, event_id, tx, ty)
    }))
    .unwrap_or(-8)
}

/// Authoritative placement in Rust. Returns `PlacementStatus` ordinal (`0` = Placed).
///
/// # Safety
/// `handle` must be null or a live `EidolithRuntime`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_place_v2(
    handle: *mut EidolithRuntime,
    session_id: u64,
    event_id: u64,
    tx: i32,
    ty: i32,
    tile: u8,
) -> i32 {
    if handle.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let rt = unsafe { &mut *handle };
        rt.vesper_place(session_id, event_id, tx, ty, tile)
    }))
    .unwrap_or(-8)
}

/// Authoritative recipe craft in Rust (`0`=PRESS_STONE, `1`=KINDLE_LUMEN). Returns `1`/`0`.
///
/// # Safety
/// `handle` must be null or a live `EidolithRuntime`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_craft_v2(
    handle: *mut EidolithRuntime,
    recipe_id: u32,
    amount: i32,
) -> i32 {
    if handle.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let rt = unsafe { &mut *handle };
        i32::from(rt.vesper_craft(recipe_id, amount))
    }))
    .unwrap_or(-8)
}

/// Authoritative Mossbound Pick craft in Rust. Returns `1`/`0`.
///
/// # Safety
/// `handle` must be null or a live `EidolithRuntime`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_craft_pick_v2(handle: *mut EidolithRuntime) -> i32 {
    if handle.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let rt = unsafe { &mut *handle };
        i32::from(rt.vesper_craft_pick())
    }))
    .unwrap_or(-8)
}

/// Authoritative trail camp build in Rust. Returns `1`/`0`.
///
/// # Safety
/// `handle` must be null or a live `EidolithRuntime`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_build_camp_v2(
    handle: *mut EidolithRuntime,
    x0: i32,
    y0: i32,
) -> i32 {
    if handle.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let rt = unsafe { &mut *handle };
        i32::from(rt.vesper_build_camp(x0, y0))
    }))
    .unwrap_or(-8)
}

/// Authoritative switchback step build in Rust. Returns `1`/`0`.
///
/// # Safety
/// `handle` must be null or a live `EidolithRuntime`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_build_switchback_v2(
    handle: *mut EidolithRuntime,
    x0: i32,
    y0: i32,
    dir: i32,
) -> i32 {
    if handle.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let rt = unsafe { &mut *handle };
        i32::from(rt.vesper_build_switchback(x0, y0, dir))
    }))
    .unwrap_or(-8)
}

/// Authoritative pilot cut bore in Rust. Returns `1`/`0`.
///
/// # Safety
/// `handle` must be null or a live `EidolithRuntime`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_pilot_cut_v2(
    handle: *mut EidolithRuntime,
    tx: i32,
    ty: i32,
    dir: i32,
) -> i32 {
    if handle.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let rt = unsafe { &mut *handle };
        i32::from(rt.vesper_pilot_cut(tx, ty, dir))
    }))
    .unwrap_or(-8)
}

/// Authoritative Lumen charge spend in Rust. Returns `1`/`0`.
///
/// # Safety
/// `handle` must be null or a live `EidolithRuntime`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_spend_lumen_v2(handle: *mut EidolithRuntime) -> i32 {
    if handle.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let rt = unsafe { &mut *handle };
        i32::from(rt.vesper_spend_lumen())
    }))
    .unwrap_or(-8)
}

/// Read read-only snapshot from the single Rust VesperWorld authority.
///
/// # Safety
/// `handle`, `out_pose_3`, `out_inv_6`, and `out_meta_4` must be valid.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_read_snapshot_v2(
    handle: *mut EidolithRuntime,
    out_pose_3: *mut f64,
    out_inv_6: *mut i32,
    out_meta_4: *mut i64,
) -> i32 {
    if handle.is_null() || out_pose_3.is_null() || out_inv_6.is_null() || out_meta_4.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let rt = unsafe { &*handle };
        let w = rt.vesper();
        unsafe {
            *out_pose_3.add(0) = w.x;
            *out_pose_3.add(1) = w.y;
            *out_pose_3.add(2) = w.vy;
            for (i, &val) in w.inventory.iter().enumerate() {
                *out_inv_6.add(i) = val;
            }
            *out_meta_4.add(0) = w.clock_ticks;
            *out_meta_4.add(1) = w.terrain_epoch;
            *out_meta_4.add(2) = i64::from(w.owns_mossbound_pick);
            *out_meta_4.add(3) = w.lamp_count;
        }
        0
    }))
    .unwrap_or(-8)
}

/// Sample tile IDs directly from the authoritative Rust VesperWorld viewport.
///
/// # Safety
/// `handle` must be valid; `out_cells` must be writable for `cols * rows` bytes.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_sample_viewport_v2(
    handle: *mut EidolithRuntime,
    left: i32,
    top: i32,
    cols: usize,
    rows: usize,
    out_cells: *mut u8,
) -> i32 {
    if handle.is_null() || out_cells.is_null() || cols == 0 || rows == 0 {
        return -1;
    }
    let Some(total) = cols.checked_mul(rows) else {
        return -2;
    };
    if total > 16_384 {
        return -2;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let rt = unsafe { &*handle };
        let slice = unsafe { slice::from_raw_parts_mut(out_cells, total) };
        rt.vesper_sample_viewport(left, top, cols, rows, slice) as i32
    }))
    .unwrap_or(-8)
}

/// Begin the authoritative Bell Below trial inside Rust. Returns `1`/`0`.
///
/// # Safety
/// `handle` must be null or a live `EidolithRuntime`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_bell_begin_v2(
    handle: *mut EidolithRuntime,
    x: i32,
    y: i32,
    lamp_x: i32,
    warning_window: i32,
) -> i32 {
    if handle.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let rt = unsafe { &mut *handle };
        i32::from(rt.vesper_bell_begin(x, y, lamp_x, warning_window))
    }))
    .unwrap_or(-8)
}

/// Tick the authoritative Bell Below trial inside Rust.
/// Writes `[state, resonance, focus, remaining, guard_window(0/1), has_site(0/1)]` into `out_view_6`.
///
/// # Safety
/// `handle` and `out_view_6` must be valid.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_bell_tick_v2(
    handle: *mut EidolithRuntime,
    guard_pressed: u8,
    out_view_6: *mut i64,
) -> i32 {
    if handle.is_null() || out_view_6.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let rt = unsafe { &mut *handle };
        let v = rt.vesper_bell_tick(guard_pressed != 0);
        unsafe {
            *out_view_6.add(0) = i64::from(v.state);
            *out_view_6.add(1) = i64::from(v.resonance);
            *out_view_6.add(2) = i64::from(v.focus);
            *out_view_6.add(3) = v.remaining;
            *out_view_6.add(4) = i64::from(v.guard_window);
            *out_view_6.add(5) = i64::from(v.site.is_some());
        }
        v.state
    }))
    .unwrap_or(-8)
}

/// Cancel the active Bell Below trial inside Rust.
///
/// # Safety
/// `handle` must be null or a live `EidolithRuntime`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_world_bell_cancel_v2(handle: *mut EidolithRuntime) {
    if !handle.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            let rt = unsafe { &mut *handle };
            rt.vesper_bell_cancel();
        }));
    }
}

