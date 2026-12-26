//! Versioned C ABI for EIDOLITH v0.4.0 LEVIATHAN subsystems.
#![deny(unsafe_op_in_unsafe_fn)]

use eidolith::combat::Element;
use eidolith::ecosystem::EcosystemWorld2D;
use eidolith::kinetics_v2::{TerrainQuery2D, TileSurface2D};
use eidolith::living_terrain::LivingTerrainWorld2D;
use eidolith::lumen_v2::{LumenParticleSystem2D, LumenQualityPreset};
use eidolith::projectiles::{ProjectileKind, ProjectileSpec, ProjectileWorld2D};
use eidolith::worldforge::cosmogenesis::materials::CosmoMatter;
use std::panic::{catch_unwind, AssertUnwindSafe};

pub const EIDOLITH_LEVIATHAN_ABI_VERSION: u32 = 1;
const ERR_NULL: i32 = -1;
const ERR_BAD_ARG: i32 = -2;
const ERR_FULL: i32 = -3;
const ERR_PANIC: i32 = -4;

struct FlatLivingQuery<'a>(&'a LivingTerrainWorld2D);

impl<'a> TerrainQuery2D for FlatLivingQuery<'a> {
    fn surface(&self, tx: i32, ty: i32) -> TileSurface2D {
        if self.0.get(tx, ty).matter.is_solid() {
            TileSurface2D::Solid
        } else {
            TileSurface2D::Empty
        }
    }
}

pub struct EidolithLeviathanHandle {
    projectiles: ProjectileWorld2D,
    ecosystem: EcosystemWorld2D,
    terrain: LivingTerrainWorld2D,
    particles: LumenParticleSystem2D,
    quality: LumenQualityPreset,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EidolithProjectileSpawnV1 {
    pub kind: u8,
    pub element: u8,
    pub faction: u8,
    pub pierce: u8,
    pub bounces: u8,
    pub _pad: [u8; 3],
    pub owner_id: u32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub damage: f32,
    pub aoe_radius: f32,
    pub life_ticks: u16,
    pub _pad2: u16,
    pub flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EidolithProjectileSnapV1 {
    pub handle_index: u32,
    pub handle_gen: u32,
    pub kind: u8,
    pub element: u8,
    pub faction: u8,
    pub stuck: u8,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub radius: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EidolithLeviathanStatsV1 {
    pub abi_version: u32,
    pub active_projectiles: u32,
    pub eco_entities: u32,
    pub living_active_chunks: u32,
    pub active_particles: u32,
    pub last_terrain_transfers: u32,
    pub last_terrain_reactions: u32,
    pub quality_preset: u32,
}

#[no_mangle]
pub extern "C" fn eidolith_leviathan_abi_version_v1() -> u32 {
    EIDOLITH_LEVIATHAN_ABI_VERSION
}

#[no_mangle]
pub extern "C" fn eidolith_leviathan_create_v1(
    max_projectiles: u32,
    max_eco_entities: u32,
    max_particles: u32,
) -> *mut EidolithLeviathanHandle {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let proj_cap = (max_projectiles as usize).clamp(16, ProjectileWorld2D::MAX_CAPACITY);
        let eco_cap = (max_eco_entities as usize).clamp(16, 4096);
        let part_cap = (max_particles as usize).clamp(64, LumenParticleSystem2D::MAX_CAPACITY);
        let handle = EidolithLeviathanHandle {
            projectiles: ProjectileWorld2D::new(proj_cap),
            ecosystem: EcosystemWorld2D::new(eco_cap, 256),
            terrain: LivingTerrainWorld2D::new(16),
            particles: LumenParticleSystem2D::new(part_cap),
            quality: LumenQualityPreset::High,
        };
        Box::into_raw(Box::new(handle))
    }));
    res.unwrap_or(std::ptr::null_mut())
}

/// # Safety
/// `handle` must be null or a live pointer returned by `eidolith_leviathan_create_v1`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_leviathan_destroy_v1(handle: *mut EidolithLeviathanHandle) {
    if handle.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: caller transfers unique ownership of handle from create_v1.
        drop(unsafe { Box::from_raw(handle) });
    }));
}

/// # Safety
/// `handle` and `spec` must point to live, non-overlapping objects.
#[no_mangle]
pub unsafe extern "C" fn eidolith_leviathan_spawn_projectile_v1(
    handle: *mut EidolithLeviathanHandle,
    spec: *const EidolithProjectileSpawnV1,
    out_index: *mut u32,
    out_gen: *mut u32,
) -> i32 {
    if handle.is_null() || spec.is_null() {
        return ERR_NULL;
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: non-null caller-owned pointers guaranteed valid for call duration.
        let h = unsafe { &mut *handle };
        let s = unsafe { &*spec };
        let mut ps = ProjectileSpec::preset(
            ProjectileKind::from_u8(s.kind),
            s.owner_id,
            s.faction,
            s.x,
            s.y,
            s.vx,
            s.vy,
        );
        ps.element = Element::from_u8(s.element);
        ps.pierce_remaining = s.pierce;
        ps.bounces_remaining = s.bounces;
        ps.damage = s.damage.max(0.0);
        ps.aoe_radius = s.aoe_radius.max(0.0);
        if s.life_ticks > 0 {
            ps.life_ticks = s.life_ticks;
        }
        if s.flags != 0 {
            ps.flags = s.flags;
        }
        let Some(ph) = h.projectiles.spawn(ps) else {
            return ERR_FULL;
        };
        if !out_index.is_null() {
            unsafe { *out_index = ph.index };
        }
        if !out_gen.is_null() {
            unsafe { *out_gen = ph.generation };
        }
        0
    }));
    res.unwrap_or(ERR_PANIC)
}

/// # Safety
/// `handle` must be a live pointer returned by `eidolith_leviathan_create_v1`.
#[no_mangle]
pub unsafe extern "C" fn eidolith_leviathan_step_v1(
    handle: *mut EidolithLeviathanHandle,
    dt_secs: f32,
) -> i32 {
    if handle.is_null() || !dt_secs.is_finite() || dt_secs < 0.0 {
        return ERR_BAD_ARG;
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: caller guarantees exclusive access.
        let h = unsafe { &mut *handle };
        let stats = h.terrain.step();
        let q = FlatLivingQuery(&h.terrain);
        h.projectiles.step(dt_secs, &q, &[]);
        h.particles.step(dt_secs);
        (stats.fluid_transfers + stats.reactions) as i32
    }));
    res.unwrap_or(ERR_PANIC)
}

/// # Safety
/// `handle` must be live; `out_snaps` must be valid for `cap` entries if non-null.
#[no_mangle]
pub unsafe extern "C" fn eidolith_leviathan_read_projectiles_v1(
    handle: *const EidolithLeviathanHandle,
    out_snaps: *mut EidolithProjectileSnapV1,
    cap: u32,
) -> i32 {
    if handle.is_null() || (cap > 0 && out_snaps.is_null()) {
        return ERR_NULL;
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: immutable access to live runtime handle.
        let h = unsafe { &*handle };
        let mut tmp = Vec::with_capacity((cap as usize).min(h.projectiles.active_count()));
        h.projectiles.write_snapshots(&mut tmp, cap as usize);
        let written = tmp.len();
        for (i, sn) in tmp.iter().enumerate() {
            // SAFETY: caller allocated at least `cap` elements.
            unsafe {
                *out_snaps.add(i) = EidolithProjectileSnapV1 {
                    handle_index: sn.handle.index,
                    handle_gen: sn.handle.generation,
                    kind: sn.kind as u8,
                    element: sn.element as u8,
                    faction: sn.faction,
                    stuck: u8::from(sn.stuck),
                    x: sn.x,
                    y: sn.y,
                    vx: sn.vx,
                    vy: sn.vy,
                    radius: sn.radius,
                };
            }
        }
        written as i32
    }));
    res.unwrap_or(ERR_PANIC)
}

/// # Safety
/// `handle` and `out_stats` must be valid pointers.
#[no_mangle]
pub unsafe extern "C" fn eidolith_leviathan_stats_v1(
    handle: *const EidolithLeviathanHandle,
    out_stats: *mut EidolithLeviathanStatsV1,
) -> i32 {
    if handle.is_null() || out_stats.is_null() {
        return ERR_NULL;
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: valid non-null pointers.
        let h = unsafe { &*handle };
        unsafe {
            *out_stats = EidolithLeviathanStatsV1 {
                abi_version: EIDOLITH_LEVIATHAN_ABI_VERSION,
                active_projectiles: h.projectiles.active_count() as u32,
                eco_entities: h.ecosystem.entity_count() as u32,
                living_active_chunks: h.terrain.active_chunks() as u32,
                active_particles: h.particles.active_count() as u32,
                last_terrain_transfers: h.terrain.last_stats.fluid_transfers,
                last_terrain_reactions: h.terrain.last_stats.reactions,
                quality_preset: h.quality as u32,
            };
        }
        0
    }));
    res.unwrap_or(ERR_PANIC)
}

/// # Safety
/// `handle` must be a live pointer.
#[no_mangle]
pub unsafe extern "C" fn eidolith_leviathan_set_quality_v1(
    handle: *mut EidolithLeviathanHandle,
    preset: u32,
) -> i32 {
    if handle.is_null() {
        return ERR_NULL;
    }
    let q = match preset {
        0 => LumenQualityPreset::Low,
        1 => LumenQualityPreset::Medium,
        2 => LumenQualityPreset::High,
        3 => LumenQualityPreset::Ultra,
        _ => return ERR_BAD_ARG,
    };
    let h = unsafe { &mut *handle };
    h.quality = q;
    0
}

/// # Safety
/// `handle` must be a live pointer.
#[no_mangle]
pub unsafe extern "C" fn eidolith_leviathan_set_matter_v1(
    handle: *mut EidolithLeviathanHandle,
    wx: i32,
    wy: i32,
    matter_id: u8,
    protected_flag: u8,
) -> i32 {
    if handle.is_null() {
        return ERR_NULL;
    }
    let Some(matter) = CosmoMatter::from_u8(matter_id) else {
        return ERR_BAD_ARG;
    };
    let res = catch_unwind(AssertUnwindSafe(|| {
        let h = unsafe { &mut *handle };
        h.terrain.set_matter(wx, wy, matter, protected_flag != 0);
        0
    }));
    res.unwrap_or(ERR_PANIC)
}
