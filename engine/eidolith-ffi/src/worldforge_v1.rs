//! Independent world-session transport. No legacy runtime handle or save is modified.
use eidolith::chunk::Viewport;
use eidolith::genesis::{Matter, Size};
use eidolith::worldforge::{Profile, WorldKey, WorldSession, MAX_EDITS};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::{ptr, slice};

const INVALID: i32 = -1;
const SHORT_BUFFER: i32 = -2;
const PANIC: i32 = -3;
const MAX_SAVE_BYTES: usize = 31 + 19 + MAX_EDITS * 11;
const MAX_VIEW_AREA: usize = 128 * 128;

#[repr(C)]
pub struct WorldForgeSpecV1 {
    pub abi_version: u32,
    pub size_index: u32,
    pub seed: i64,
    pub world_id: [u8; 16],
    pub chunk_limit: u32,
    pub edit_limit: u32,
}

impl WorldForgeSpecV1 {
    fn key(&self) -> Option<WorldKey> {
        (self.abi_version == 1).then_some(())?;
        Some(WorldKey {
            id: self.world_id,
            seed: self.seed,
            size: *Size::ALL.get(self.size_index as usize)?,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorldForgeRectV1 {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl WorldForgeRectV1 {
    fn view(self) -> Viewport {
        Viewport {
            left: self.left,
            top: self.top,
            right: self.right,
            bottom: self.bottom,
        }
    }

    fn area(self) -> Option<usize> {
        let w = i64::from(self.right) - i64::from(self.left) + 1;
        let h = i64::from(self.bottom) - i64::from(self.top) + 1;
        (1..=128).contains(&w).then_some(())?;
        (1..=128).contains(&h).then_some(())?;
        Some((w * h) as usize)
    }
}

pub struct WorldForgeV1(WorldSession);

fn shield(f: impl FnOnce() -> i32) -> i32 {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(PANIC)
}

/// # Safety
/// `spec` points to an initialized spec. A nonempty save is valid, immutable
/// storage. Pass null and zero for new worlds. Pointers are never retained.
#[no_mangle]
pub unsafe extern "C" fn eidolith_worldforge_open_v1(
    spec: *const WorldForgeSpecV1,
    save: *const u8,
    save_len: usize,
) -> *mut WorldForgeV1 {
    // SAFETY: forwards the caller's pointer contract unchanged.
    unsafe { eidolith_worldforge_open_profile_v1(spec, Profile::Classic as u32, save, save_len) }
}

/// # Safety
/// Same pointer and lifetime contract as eidolith_worldforge_open_v1.
#[no_mangle]
pub unsafe extern "C" fn eidolith_worldforge_open_profile_v1(
    spec: *const WorldForgeSpecV1,
    generator: u32,
    save: *const u8,
    save_len: usize,
) -> *mut WorldForgeV1 {
    let profile = match generator {
        1 => Profile::Classic,
        2 => Profile::Continental,
        _ => return ptr::null_mut(),
    };
    if spec.is_null() || spec.align_offset(std::mem::align_of::<WorldForgeSpecV1>()) != 0 || save_len > MAX_SAVE_BYTES
        || (save.is_null() && save_len != 0)
    {
        return ptr::null_mut();
    }
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: the caller keeps the aligned spec alive and initialized.
        let spec = unsafe { &*spec };
        let key = spec.key()?;
        let chunks = spec.chunk_limit as usize;
        let edits = spec.edit_limit as usize;
        let world = if save_len == 0 {
            WorldSession::new_with_profile(key, chunks, edits, profile)?
        } else {
            // SAFETY: the caller promises a live byte array; its size is bounded.
            let bytes = unsafe { slice::from_raw_parts(save, save_len) };
            WorldSession::reopen_with_profile(key, chunks, edits, profile, bytes).ok()?
        };
        Some(Box::into_raw(Box::new(WorldForgeV1(world))))
    }))
    .ok()
    .flatten()
    .unwrap_or(ptr::null_mut())
}

/// # Safety
/// Non-null handle must be returned by open and used on one owner thread.
/// Close exactly once and do not use it again.
#[no_mangle]
pub unsafe extern "C" fn eidolith_worldforge_close_v1(handle: *mut WorldForgeV1) {
    if !handle.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            // SAFETY: unique live allocation transferred by the caller.
            drop(unsafe { Box::from_raw(handle) });
        }));
    }
}

/// # Safety
/// Live handle with exclusive use on its owner thread.
#[no_mangle]
pub unsafe extern "C" fn eidolith_worldforge_advance_v1(
    handle: *mut WorldForgeV1,
    rect: WorldForgeRectV1,
    budget: u32,
) -> i32 {
    if handle.is_null() || rect.area().is_none() {
        return INVALID;
    }
    shield(|| {
        // SAFETY: the caller holds a live exclusive handle.
        match unsafe { &mut *handle }.0.advance(rect.view(), budget as usize) {
            Some(true) => 1,
            Some(false) => 0,
            None => INVALID,
        }
    })
}

/// # Safety
/// Live exclusive handle; palette points to 11 initialized bytes in Matter
/// order; output points to writable storage for output_cap bytes. Both
/// buffers are separate from the handle. No borrowed memory is retained.
#[no_mangle]
pub unsafe extern "C" fn eidolith_worldforge_project_v1(
    handle: *const WorldForgeV1,
    rect: WorldForgeRectV1,
    palette: *const u8,
    output: *mut u8,
    output_cap: usize,
) -> i32 {
    let Some(needed) = rect.area() else { return INVALID };
    if handle.is_null() || palette.is_null() || output.is_null() {
        return INVALID;
    }
    if output_cap < needed {
        return SHORT_BUFFER;
    }
    shield(|| {
        // SAFETY: palette is an initialized 11-byte array; copy it before writes.
        let palette = unsafe { palette.cast::<[u8; 11]>().read() };
        // Stage the complete plane. Foreign output may be uninitialized.
        let mut scratch = [0u8; MAX_VIEW_AREA];
        // SAFETY: the caller holds a live handle not shared with other calls.
        let Some(n) = unsafe { &*handle }.0.write_viewport(
            rect.view(),
            &mut scratch[..needed],
            |_, _, sample| palette[sample.cell.matter as usize],
        ) else { return 0 };
        // SAFETY: output capacity was checked, and scratch is independent.
        unsafe { ptr::copy_nonoverlapping(scratch.as_ptr(), output, n) };
        n as i32
    })
}

/// # Safety
/// Live handle with exclusive use on its owner thread.
#[no_mangle]
pub unsafe extern "C" fn eidolith_worldforge_edit_v1(
    handle: *mut WorldForgeV1,
    x: i32,
    y: i32,
    material: u8,
) -> i32 {
    use Matter::*;
    let allowed = [Air, Water, Lava, Soil, Stone, Ice, Reef, Sand, Aetherstone, Obsidian];
    let Some(&m) = allowed.get(usize::from(material)) else { return INVALID };
    if handle.is_null() {
        return INVALID;
    }
    shield(|| {
        // SAFETY: the caller holds a live exclusive handle.
        unsafe { &mut *handle }.0.edit(x, y, m).map_or(INVALID, |()| 1)
    })
}

/// # Safety
/// Live handle; non-null output points to writable storage for output_cap
/// bytes disjoint from the handle. Null plus zero queries the needed length.
#[no_mangle]
pub unsafe extern "C" fn eidolith_worldforge_save_v1(
    handle: *const WorldForgeV1,
    output: *mut u8,
    output_cap: usize,
) -> i32 {
    if handle.is_null() || (output.is_null() && output_cap != 0) {
        return INVALID;
    }
    shield(|| {
        // SAFETY: live handle used exclusively by the caller.
        let data = unsafe { &*handle }.0.snapshot();
        if !output.is_null() {
            if output_cap < data.len() {
                return SHORT_BUFFER;
            }
            // SAFETY: destination valid for these bytes, independently owned.
            unsafe { ptr::copy_nonoverlapping(data.as_ptr(), output, data.len()) };
        }
        data.len() as i32
    })
}
