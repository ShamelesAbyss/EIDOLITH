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
}
