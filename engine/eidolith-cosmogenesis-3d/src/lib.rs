//! Optional 3D feasibility prototype (Universalis U1) reusing `WorldDescriptor`
//! and `hash_domain` across adjacent `16x16x16` bricks with:
//! - Complete 6-face (`+X/-X/+Y/-Y/+Z/-Z`) neighbor-culled mesh extraction
//! - Outward counter-clockwise winding & unit normals
//! - Cross-brick seam culling & central-difference normals
//! - Deterministic multi-brick edit serialization (`serialize_edits` / `deserialize_edits`)
//! - Wavefront OBJ export & curved-world local-up helper
//!
//! **Explicit scope:** Standalone research prototype — NOT a complete 3D game
//! engine or orbital planet streaming system. Zero weight on 2D Android consumers.

use eidolith::worldforge::cosmogenesis::descriptor::{hash_domain, WorldDescriptor, DOMAIN_ROCK};
use std::collections::BTreeMap;

pub const BRICK_SIDE: i32 = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct BrickKey {
    pub bx: i32,
    pub by: i32,
    pub bz: i32,
}

/// Indexed triangle mesh for one `16x16x16` brick with unit outward face normals.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BrickMesh {
    pub vertices: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}

/// Sample signed integer density field at `(x, y, z)` (`> 0` solid, `<= 0` air).
pub fn sample_density(desc: WorldDescriptor, x: i32, y: i32, z: i32) -> i32 {
    let fp = desc.fingerprint();
    let h = hash_domain(fp, DOMAIN_ROCK, z as u32 as u64, x, y, 31) & 0xFF;
    (y * 12) + (h as i32) - 180
}

struct FaceDef {
    neighbor: [i32; 3],
    normal: [f32; 3],
    /// Four corners ordered CCW when viewed from outside the solid voxel.
    corners: [[f32; 3]; 4],
}

const SIX_FACES: [FaceDef; 6] = [
    // +X
    FaceDef {
        neighbor: [1, 0, 0],
        normal: [1.0, 0.0, 0.0],
        corners: [
            [1.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0, 1.0, 1.0],
        ],
    },
    // -X
    FaceDef {
        neighbor: [-1, 0, 0],
        normal: [-1.0, 0.0, 0.0],
        corners: [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 1.0],
            [0.0, 1.0, 0.0],
        ],
    },
    // +Y
    FaceDef {
        neighbor: [0, 1, 0],
        normal: [0.0, 1.0, 0.0],
        corners: [
            [0.0, 1.0, 1.0],
            [1.0, 1.0, 1.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ],
    },
    // -Y
    FaceDef {
        neighbor: [0, -1, 0],
        normal: [0.0, -1.0, 0.0],
        corners: [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
        ],
    },
    // +Z
    FaceDef {
        neighbor: [0, 0, 1],
        normal: [0.0, 0.0, 1.0],
        corners: [
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 1.0],
        ],
    },
    // -Z
    FaceDef {
        neighbor: [0, 0, -1],
        normal: [0.0, 0.0, -1.0],
        corners: [
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, 0.0],
        ],
    },
];

/// Sparse 3D brick volume supporting cross-brick edits, full 6-face meshing & persistence.
pub struct BrickVolume {
    pub desc: WorldDescriptor,
    pub edits: BTreeMap<(i32, i32, i32), i32>,
}

impl BrickVolume {
    pub fn new(desc: WorldDescriptor) -> Self {
        Self {
            desc,
            edits: BTreeMap::new(),
        }
    }

    pub fn edit(&mut self, x: i32, y: i32, z: i32, density: i32) {
        self.edits.insert((x, y, z), density);
    }

    pub fn sample(&self, x: i32, y: i32, z: i32) -> i32 {
        self.edits
            .get(&(x, y, z))
            .copied()
            .unwrap_or_else(|| sample_density(self.desc, x, y, z))
    }

    /// Central-difference seam normal (integer gradient vector).
    pub fn normal_at(&self, x: i32, y: i32, z: i32) -> [i32; 3] {
        [
            self.sample(x - 1, y, z) - self.sample(x + 1, y, z),
            self.sample(x, y - 1, z) - self.sample(x, y + 1, z),
            self.sample(x, y, z - 1) - self.sample(x, y, z + 1),
        ]
    }

    /// Extract all 6 neighbor-culled faces across brick boundaries with CCW outward
    /// winding and unit normals.
    pub fn extract_brick_mesh(&self, brick: BrickKey) -> BrickMesh {
        self.extract_brick_mesh_impl(brick, false)
    }

    fn extract_brick_mesh_impl(&self, brick: BrickKey, ignore_cross_brick_neighbors: bool) -> BrickMesh {
        let mut mesh = BrickMesh::default();
        let x0 = brick.bx * BRICK_SIDE;
        let y0 = brick.by * BRICK_SIDE;
        let z0 = brick.bz * BRICK_SIDE;

        for dz in 0..BRICK_SIDE {
            for dy in 0..BRICK_SIDE {
                for dx in 0..BRICK_SIDE {
                    let x = x0 + dx;
                    let y = y0 + dy;
                    let z = z0 + dz;
                    if self.sample(x, y, z) <= 0 {
                        continue;
                    }
                    for f in &SIX_FACES {
                        let nx = x + f.neighbor[0];
                        let ny = y + f.neighbor[1];
                        let nz = z + f.neighbor[2];
                        let outside_brick = nx < x0
                            || nx >= x0 + BRICK_SIDE
                            || ny < y0
                            || ny >= y0 + BRICK_SIDE
                            || nz < z0
                            || nz >= z0 + BRICK_SIDE;
                        let exposed = if ignore_cross_brick_neighbors && outside_brick {
                            true
                        } else {
                            self.sample(nx, ny, nz) <= 0
                        };
                        if exposed {
                            let base = mesh.vertices.len() as u32;
                            for c in &f.corners {
                                mesh.vertices.push([x as f32 + c[0], y as f32 + c[1], z as f32 + c[2]]);
                                mesh.normals.push(f.normal);
                            }
                            mesh.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
                        }
                    }
                }
            }
        }
        mesh
    }

    /// Export full 6-face neighbor-culled brick mesh as Wavefront OBJ with vertex normals.
    pub fn export_brick_mesh_obj(&self, brick: BrickKey) -> String {
        let mesh = self.extract_brick_mesh(brick);
        let mut out = String::from("# EIDOLITH Universalis U1 6-Face Brick Mesh\n");
        for v in &mesh.vertices {
            out.push_str(&format!("v {} {} {}\n", v[0], v[1], v[2]));
        }
        for n in &mesh.normals {
            out.push_str(&format!("vn {} {} {}\n", n[0], n[1], n[2]));
        }
        for tri in mesh.indices.chunks_exact(3) {
            let a = tri[0] + 1;
            let b = tri[1] + 1;
            let c = tri[2] + 1;
            out.push_str(&format!("f {a}//{a} {b}//{b} {c}//{c}\n"));
        }
        out
    }

    /// Backward-compatible single-call OBJ export alias.
    pub fn export_brick_obj(&self, brick: BrickKey) -> String {
        self.export_brick_mesh_obj(brick)
    }

    /// Serialize sparse multi-brick edits deterministically (little-endian `EU3D` v1).
    pub fn serialize_edits(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(12 + self.edits.len() * 16);
        out.extend_from_slice(b"EU3D");
        out.extend_from_slice(&1u32.to_le_bytes());
        out.extend_from_slice(&(self.edits.len() as u32).to_le_bytes());
        for (&(x, y, z), &density) in &self.edits {
            out.extend_from_slice(&x.to_le_bytes());
            out.extend_from_slice(&y.to_le_bytes());
            out.extend_from_slice(&z.to_le_bytes());
            out.extend_from_slice(&density.to_le_bytes());
        }
        out
    }

    /// Deserialize `EU3D` v1 multi-brick edits back into `self.edits` with strict bounds checks.
    pub fn deserialize_edits(&mut self, bytes: &[u8]) -> Result<usize, &'static str> {
        if bytes.len() < 12 {
            return Err("truncated EU3D header");
        }
        if &bytes[0..4] != b"EU3D" {
            return Err("bad EU3D magic");
        }
        let ver = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
        if ver != 1 {
            return Err("unsupported EU3D version");
        }
        let count = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
        let expected = count
            .checked_mul(16)
            .and_then(|n| n.checked_add(12))
            .ok_or("EU3D length overflow")?;
        if bytes.len() != expected {
            return Err("EU3D byte length mismatch");
        }
        let mut map = BTreeMap::new();
        for i in 0..count {
            let o = 12 + i * 16;
            let x = i32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
            let y = i32::from_le_bytes([bytes[o + 4], bytes[o + 5], bytes[o + 6], bytes[o + 7]]);
            let z = i32::from_le_bytes([bytes[o + 8], bytes[o + 9], bytes[o + 10], bytes[o + 11]]);
            let d = i32::from_le_bytes([bytes[o + 12], bytes[o + 13], bytes[o + 14], bytes[o + 15]]);
            map.insert((x, y, z), d);
        }
        self.edits = map;
        Ok(count)
    }
}

/// Curved-world local-up coordinate model (isolated 3D feasibility track).
pub fn curved_local_up_milli(x: i32, y: i32, z: i32) -> [i32; 3] {
    let fx = i64::from(x);
    let fy = i64::from(y);
    let fz = i64::from(z);
    let mag_sq = fx * fx + fy * fy + fz * fz;
    if mag_sq == 0 {
        return [0, 1000, 0];
    }
    let mag = (mag_sq as f64).sqrt().max(1.0);
    [
        ((fx as f64 * 1000.0) / mag) as i32,
        ((fy as f64 * 1000.0) / mag) as i32,
        ((fz as f64 * 1000.0) / mag) as i32,
    ]
}

/// Asynchronous mesh ticket rejecting stale revisions cleanly.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MeshTicket {
    pub brick: BrickKey,
    pub revision: u64,
}

pub fn accept_mesh_ticket(current_rev: u64, ticket: MeshTicket) -> bool {
    ticket.revision == current_rev
}

// =============================================================================
// Universalis U1/U2/U3 — Multi-material field, Multi-LOD mesher, 3D swept CCD,
// Cube-sphere planetary coordinates & origin rebasing.
// =============================================================================

pub const VOXEL_AIR: u8 = 0;
pub const VOXEL_TOPSOIL: u8 = 1;
pub const VOXEL_STONE: u8 = 2;
pub const VOXEL_BASALT: u8 = 3;
pub const VOXEL_ORE: u8 = 4;
pub const VOXEL_CRYSTAL: u8 = 5;

/// U1: Multi-material 3D volumetric terrain sampler combining surface hills,
/// subterranean caves, deep strata, ore pockets, and crystal seams.
pub fn sample_voxel_material(desc: WorldDescriptor, x: i32, y: i32, z: i32) -> u8 {
    let d = sample_density(desc, x, y, z);
    if d <= 0 {
        return VOXEL_AIR;
    }
    let fp = desc.fingerprint();
    let cave = hash_domain(fp, DOMAIN_ROCK, z as u32 as u64, x / 2, y / 2, 77) & 0xFF;
    if d > 36 && cave > 224 {
        return VOXEL_AIR; // 3D volumetric cavern
    }
    if d < 28 {
        return VOXEL_TOPSOIL;
    }
    let vein = hash_domain(fp, DOMAIN_ROCK, z as u32 as u64, x, y, 113) & 0xFF;
    if d > 110 && vein > 238 {
        return VOXEL_CRYSTAL;
    }
    if d > 60 && vein > 232 {
        return VOXEL_ORE;
    }
    if d > 120 {
        VOXEL_BASALT
    } else {
        VOXEL_STONE
    }
}

/// U2: Multi-LOD neighbor-culled brick mesh extraction (`lod_step` in `{1, 2, 4}`).
pub fn extract_brick_mesh_lod(vol: &BrickVolume, brick: BrickKey, lod_step: i32) -> BrickMesh {
    let step = match lod_step {
        1 | 2 | 4 => lod_step,
        _ => 1,
    };
    if step == 1 {
        return vol.extract_brick_mesh(brick);
    }
    let mut mesh = BrickMesh::default();
    let x0 = brick.bx * BRICK_SIDE;
    let y0 = brick.by * BRICK_SIDE;
    let z0 = brick.bz * BRICK_SIDE;
    let sf = step as f32;
    let mut dz = 0;
    while dz < BRICK_SIDE {
        let mut dy = 0;
        while dy < BRICK_SIDE {
            let mut dx = 0;
            while dx < BRICK_SIDE {
                let x = x0 + dx;
                let y = y0 + dy;
                let z = z0 + dz;
                if vol.sample(x, y, z) > 0 {
                    for f in &SIX_FACES {
                        let nx = x + f.neighbor[0] * step;
                        let ny = y + f.neighbor[1] * step;
                        let nz = z + f.neighbor[2] * step;
                        if vol.sample(nx, ny, nz) <= 0 {
                            let base = mesh.vertices.len() as u32;
                            for c in &f.corners {
                                mesh.vertices.push([
                                    x as f32 + c[0] * sf,
                                    y as f32 + c[1] * sf,
                                    z as f32 + c[2] * sf,
                                ]);
                                mesh.normals.push(f.normal);
                            }
                            mesh.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
                        }
                    }
                }
                dx += step;
            }
            dy += step;
        }
        dz += step;
    }
    mesh
}

/// U2: Fixed-step 3D voxel raycast returning hit voxel coordinates & distance.
pub fn raycast_voxels_3d(
    vol: &BrickVolume,
    origin: [f32; 3],
    dir: [f32; 3],
    max_dist: f32,
) -> Option<([i32; 3], f32)> {
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if !len.is_finite() || len < 1e-6 || max_dist <= 0.0 {
        return None;
    }
    let u = [dir[0] / len, dir[1] / len, dir[2] / len];
    let step = 0.25f32;
    let mut t = 0.0f32;
    while t <= max_dist {
        let vx = (origin[0] + u[0] * t).floor() as i32;
        let vy = (origin[1] + u[1] * t).floor() as i32;
        let vz = (origin[2] + u[2] * t).floor() as i32;
        if vol.sample(vx, vy, vz) > 0 {
            return Some(([vx, vy, vz], t));
        }
        t += step;
    }
    None
}

/// U2: Minimal deterministic 3D swept AABB body for volumetric collision tests.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigidBody3D {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub half_extents: [f32; 3],
    pub on_ground: bool,
}

/// Advance a 3D body with sub-stepped anti-tunneling sweep against `vol`.
pub fn step_body_3d(vol: &BrickVolume, body: &mut RigidBody3D, dt: f32, gravity_y: f32) {
    let cdt = dt.clamp(0.0, 0.05);
    if cdt <= 0.0 {
        return;
    }
    body.vel[1] += gravity_y * cdt;
    let disp = (body.vel[0].abs().max(body.vel[1].abs()).max(body.vel[2].abs())) * cdt;
    let substeps = ((disp / 0.25).ceil() as usize).clamp(1, 256);
    let sdt = cdt / (substeps as f32);
    body.on_ground = false;
    for _ in 0..substeps {
        for axis in 0..3 {
            let next = body.pos[axis] + body.vel[axis] * sdt;
            let mut probe = body.pos;
            probe[axis] = next;
            let s = if body.vel[axis] >= 0.0 {
                probe[axis] + body.half_extents[axis] - 0.001
            } else {
                probe[axis] - body.half_extents[axis] + 0.001
            };
            let cell_coord = s.floor() as i32;
            let mut hit_pos = probe;
            hit_pos[axis] = cell_coord as f32 + 0.5;
            if vol.sample(
                hit_pos[0].floor() as i32,
                hit_pos[1].floor() as i32,
                hit_pos[2].floor() as i32,
            ) > 0
            {
                if body.vel[axis] >= 0.0 {
                    body.pos[axis] = cell_coord as f32 - body.half_extents[axis];
                    if axis == 1 {
                        body.on_ground = true;
                    }
                } else {
                    body.pos[axis] = (cell_coord + 1) as f32 + body.half_extents[axis];
                }
                body.vel[axis] = 0.0;
            } else {
                body.pos[axis] = next;
            }
        }
    }
}

/// U3: Six faces of a cube-sphere planet coordinate frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CubeFace {
    PosX,
    NegX,
    PosY,
    NegY,
    PosZ,
    NegZ,
}

impl CubeFace {
    pub const ALL: [CubeFace; 6] = [
        CubeFace::PosX,
        CubeFace::NegX,
        CubeFace::PosY,
        CubeFace::NegY,
        CubeFace::PosZ,
        CubeFace::NegZ,
    ];
}

/// Map normalized face coordinates `(u, v)` in `[-1.0, 1.0]` onto a unit sphere direction.
pub fn cube_sphere_to_unit_dir(face: CubeFace, u: f64, v: f64) -> [f64; 3] {
    let uc = u.clamp(-1.0, 1.0);
    let vc = v.clamp(-1.0, 1.0);
    let raw = match face {
        CubeFace::PosX => [1.0, vc, -uc],
        CubeFace::NegX => [-1.0, vc, uc],
        CubeFace::PosY => [uc, 1.0, -vc],
        CubeFace::NegY => [uc, -1.0, vc],
        CubeFace::PosZ => [uc, vc, 1.0],
        CubeFace::NegZ => [-uc, vc, -1.0],
    };
    let mag = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2]).sqrt().max(1e-12);
    [raw[0] / mag, raw[1] / mag, raw[2] / mag]
}

/// Bounded planetary descriptor with double-precision origin rebasing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanetDescriptor {
    pub seed: i64,
    pub radius_m: f64,
    pub max_altitude_m: f64,
}

/// Rebase a large integer sector coordinate `(gx, gy, gz)` + fractional offset
/// relative to a moving anchor `(ax, ay, az)` to keep render-local floats near zero.
pub fn rebase_sector_offset(
    global_sector: [i64; 3],
    anchor_sector: [i64; 3],
    sector_size: f32,
    local_pos: [f32; 3],
) -> [f32; 3] {
    [
        (global_sector[0] - anchor_sector[0]) as f32 * sector_size + local_pos[0],
        (global_sector[1] - anchor_sector[1]) as f32 * sector_size + local_pos[1],
        (global_sector[2] - anchor_sector[2]) as f32 * sector_size + local_pos[2],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidolith::genesis::Size;
    use eidolith::worldforge::cosmogenesis::descriptor::ModifierFlags;

    fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }

    fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    fn empty_brick(vol: &mut BrickVolume, brick: BrickKey) {
        for dz in 0..BRICK_SIDE {
            for dy in 0..BRICK_SIDE {
                for dx in 0..BRICK_SIDE {
                    vol.edit(
                        brick.bx * BRICK_SIDE + dx,
                        brick.by * BRICK_SIDE + dy,
                        brick.bz * BRICK_SIDE + dz,
                        -100,
                    );
                }
            }
        }
    }

    #[test]
    fn shared_faces_seam_normals_and_cross_brick_edit_replay() {
        let desc = WorldDescriptor::new(Size::Tiny, 20261220, ModifierFlags::NONE);
        let mut vol = BrickVolume::new(desc);

        let n1 = vol.normal_at(15, 10, 4);
        let n2 = vol.normal_at(16, 10, 4);
        assert_ne!(n1, [0, 0, 0]);
        assert_ne!(n2, [0, 0, 0]);

        vol.edit(15, 8, 4, 100);
        vol.edit(16, 8, 4, 100);
        vol.edit(15, 7, 4, -50);
        vol.edit(16, 7, 4, -50);

        let obj_a = vol.export_brick_obj(BrickKey { bx: 0, by: 0, bz: 0 });
        let obj_b = vol.export_brick_obj(BrickKey { bx: 1, by: 0, bz: 0 });
        assert!(obj_a.contains("vn ") && obj_b.contains("f "));

        assert_eq!(curved_local_up_milli(0, 1000, 0), [0, 1000, 0]);
        assert_eq!(curved_local_up_milli(1000, 0, 0), [1000, 0, 0]);
        let br = BrickKey { bx: 0, by: 0, bz: 0 };
        assert!(!accept_mesh_ticket(5, MeshTicket { brick: br, revision: 4 }));
        assert!(accept_mesh_ticket(5, MeshTicket { brick: br, revision: 5 }));
    }

    #[test]
    fn universalis_six_face_winding_culling_and_seam_negative_control() {
        let desc = WorldDescriptor::new(Size::Tiny, 99, ModifierFlags::NONE);
        let mut vol = BrickVolume::new(desc);
        let b0 = BrickKey { bx: 0, by: 0, bz: 0 };
        let b1 = BrickKey { bx: 1, by: 0, bz: 0 };
        empty_brick(&mut vol, b0);
        empty_brick(&mut vol, b1);

        // 1. Single isolated voxel -> EXACTLY 6 quads (24 verts, 12 tris, outward CCW normals!)
        vol.edit(5, 5, 5, 100);
        let single = vol.extract_brick_mesh(b0);
        assert_eq!(single.vertices.len(), 24);
        assert_eq!(single.indices.len(), 36);
        for tri in single.indices.chunks_exact(3) {
            let v0 = single.vertices[tri[0] as usize];
            let v1 = single.vertices[tri[1] as usize];
            let v2 = single.vertices[tri[2] as usize];
            let n = single.normals[tri[0] as usize];
            let c = cross(sub(v1, v0), sub(v2, v0));
            assert!(dot(c, n) > 0.9, "triangle winding must match outward normal {n:?}, cross={c:?}");
        }

        // 2. Solid interior voxel surrounded on all 6 sides -> 0 extra faces emitted for it
        empty_brick(&mut vol, b0);
        for &(dx, dy, dz) in &[
            (0, 0, 0),
            (1, 0, 0),
            (-1, 0, 0),
            (0, 1, 0),
            (0, -1, 0),
            (0, 0, 1),
            (0, 0, -1),
        ] {
            vol.edit(8 + dx, 8 + dy, 8 + dz, 100);
        }
        let cross_mesh = vol.extract_brick_mesh(b0);
        // 6 outer voxels each have 5 exposed faces = 30 quads (180 indices); center has 0!
        assert_eq!(cross_mesh.indices.len(), 30 * 6);

        // 3. Cross-brick seam continuity (x = 15 | 16) + genuine seam-regression negative control!
        empty_brick(&mut vol, b0);
        empty_brick(&mut vol, b1);
        vol.edit(15, 6, 6, 100);
        vol.edit(16, 6, 6, 100);

        let culled_a = vol.extract_brick_mesh(b0);
        let culled_b = vol.extract_brick_mesh(b1);
        assert_eq!(culled_a.indices.len(), 5 * 6, "shared +X seam face MUST be culled");
        assert_eq!(culled_b.indices.len(), 5 * 6, "shared -X seam face MUST be culled");

        // Negative control: naive brick-local-only mesher leaks 2 spurious internal seam faces!
        let naive_a = vol.extract_brick_mesh_impl(b0, true);
        let naive_b = vol.extract_brick_mesh_impl(b1, true);
        assert_eq!(naive_a.indices.len(), 6 * 6, "negative control must expose spurious +X seam face");
        assert_eq!(naive_b.indices.len(), 6 * 6, "negative control must expose spurious -X seam face");

        // 4. Deterministic multi-brick edit serialization round-trip
        let bytes = vol.serialize_edits();
        let mut vol2 = BrickVolume::new(desc);
        let count = vol2.deserialize_edits(&bytes).expect("valid EU3D payload");
        assert_eq!(count, vol.edits.len());
        assert_eq!(vol2.edits, vol.edits);
        assert!(vol2.deserialize_edits(b"BAD!").is_err());
    }

    #[test]
    fn universalis_u1_u2_u3_multilod_raycast_swept3d_and_cubesphere() {
        let desc = WorldDescriptor::new(Size::Tiny, 20261220, ModifierFlags::NONE);
        let mut vol = BrickVolume::new(desc);

        // U1 multi-material sampling returns air above and distinct solid layers below
        assert_eq!(sample_voxel_material(desc, 4, -40, 4), VOXEL_AIR);
        assert_ne!(sample_voxel_material(desc, 4, 40, 4), VOXEL_AIR);

        // U2 multi-LOD produces fewer triangles at coarser step on the surface brick (by = 0)
        let b = BrickKey { bx: 0, by: 0, bz: 0 };
        let lod1 = extract_brick_mesh_lod(&vol, b, 1);
        let lod2 = extract_brick_mesh_lod(&vol, b, 2);
        assert!(lod1.indices.len() > lod2.indices.len() && !lod2.indices.is_empty());

        // U2 3D raycast & swept anti-tunneling body against thin 1-voxel floor at y = 5
        empty_brick(&mut vol, BrickKey { bx: 0, by: 0, bz: 0 });
        vol.edit(4, 5, 4, 100);
        let hit = raycast_voxels_3d(&vol, [4.5, 0.5, 4.5], [0.0, 1.0, 0.0], 10.0);
        assert!(matches!(hit, Some(([4, 5, 4], _))));

        let mut body = RigidBody3D {
            pos: [4.5, 2.0, 4.5],
            vel: [0.0, 180.0, 0.0],
            half_extents: [0.35, 0.35, 0.35],
            on_ground: false,
        };
        step_body_3d(&vol, &mut body, 1.0 / 60.0, 24.0);
        assert!(body.pos[1] <= 4.651, "3D body tunneled through 1-voxel floor: y={}", body.pos[1]);
        assert!(body.on_ground);

        // U3 cube-sphere unit normals across all 6 faces + seam continuity + rebasing
        for face in CubeFace::ALL {
            let d = cube_sphere_to_unit_dir(face, 0.25, -0.5);
            let mag = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            assert!((mag - 1.0).abs() < 1e-9);
        }
        let e1 = cube_sphere_to_unit_dir(CubeFace::PosX, -1.0, 0.2);
        let e2 = cube_sphere_to_unit_dir(CubeFace::PosZ, 1.0, 0.2);
        assert!((e1[0] - e2[0]).abs() < 1e-9 && (e1[1] - e2[1]).abs() < 1e-9 && (e1[2] - e2[2]).abs() < 1e-9);

        let rebased = rebase_sector_offset([1_000_002, 0, -500_000], [1_000_000, 0, -500_000], 16.0, [3.0, 1.0, 2.0]);
        assert_eq!(rebased, [35.0, 1.0, 2.0]);
    }
}
