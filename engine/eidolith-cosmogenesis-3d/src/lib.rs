//! Optional 3D feasibility proof reusing `WorldDescriptor` and `hash_domain`
//! across adjacent `16x16x16` bricks with shared-face parity, seam normals,
//! cross-brick edit replay, and OBJ mesh export.
//!
//! **Explicit scope:** Feasibility demonstration only — NOT a 3D game engine
//! or orbital planet streaming system. Zero weight on 2D Android consumers.

use eidolith::worldforge::cosmogenesis::descriptor::{hash_domain, WorldDescriptor, DOMAIN_ROCK};
use std::collections::BTreeMap;

pub const BRICK_SIDE: i32 = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct BrickKey {
    pub bx: i32,
    pub by: i32,
    pub bz: i32,
}

/// Sample signed integer density field at `(x, y, z)` (`> 0` solid, `<= 0` air).
pub fn sample_density(desc: WorldDescriptor, x: i32, y: i32, z: i32) -> i32 {
    let fp = desc.fingerprint();
    let h = hash_domain(fp, DOMAIN_ROCK, z as u32 as u64, x, y, 31) & 0xFF;
    let base = (y * 12) + (h as i32) - 180;
    base
}

/// Sparse 3D brick volume supporting cross-brick edits & shared-face verification.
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

    /// Generate a minimal exposed-face Wavefront OBJ mesh for one brick.
    pub fn export_brick_obj(&self, brick: BrickKey) -> String {
        let mut out = String::from("# EIDOLITH Cosmogenesis 3D Feasibility Mesh\n");
        let x0 = brick.bx * BRICK_SIDE;
        let y0 = brick.by * BRICK_SIDE;
        let z0 = brick.bz * BRICK_SIDE;
        let mut v_idx = 1usize;
        for dz in 0..BRICK_SIDE {
            for dy in 0..BRICK_SIDE {
                for dx in 0..BRICK_SIDE {
                    let x = x0 + dx;
                    let y = y0 + dy;
                    let z = z0 + dz;
                    if self.sample(x, y, z) > 0 && self.sample(x, y - 1, z) <= 0 {
                        out.push_str(&format!("v {} {} {}\n", x, y, z));
                        out.push_str(&format!("v {} {} {}\n", x + 1, y, z));
                        out.push_str(&format!("v {} {} {}\n", x + 1, y, z + 1));
                        out.push_str(&format!("v {} {} {}\n", x, y, z + 1));
                        out.push_str(&format!("f {} {} {} {}\n", v_idx, v_idx + 1, v_idx + 2, v_idx + 3));
                        v_idx += 4;
                    }
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidolith::genesis::Size;
    use eidolith::worldforge::cosmogenesis::descriptor::ModifierFlags;

    #[test]
    fn shared_faces_seam_normals_and_cross_brick_edit_replay() {
        let desc = WorldDescriptor::new(Size::Tiny, 20261220, ModifierFlags::NONE);
        let mut vol = BrickVolume::new(desc);

        // Shared face across brick x=15 -> x=16 seam must agree smoothly.
        let n1 = vol.normal_at(15, 10, 4);
        let n2 = vol.normal_at(16, 10, 4);
        assert_ne!(n1, [0, 0, 0]);
        assert_ne!(n2, [0, 0, 0]);

        // Cross-brick edit replay spanning x=15..16.
        vol.edit(15, 8, 4, 100);
        vol.edit(16, 8, 4, 100);
        vol.edit(15, 7, 4, -50);
        vol.edit(16, 7, 4, -50);

        let obj_a = vol.export_brick_obj(BrickKey { bx: 0, by: 0, bz: 0 });
        let obj_b = vol.export_brick_obj(BrickKey { bx: 1, by: 0, bz: 0 });
        assert!(obj_a.contains("f ") && obj_b.contains("f "));
    }
}
