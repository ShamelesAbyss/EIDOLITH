//! Universalis 3D Lab — renders a real perspective-projected 3-panel triptych PPM
//! (Left = lit shaded 3D terrain, Center = world-space normal debug view, Right = depth buffer view)
//! directly from `BrickVolume::extract_brick_mesh` across adjacent bricks after carving a tunnel
//! and re-loading edits via `EU3D` v1.

use eidolith::genesis::Size;
use eidolith::worldforge::cosmogenesis::descriptor::{ModifierFlags, WorldDescriptor};
use eidolith_cosmogenesis_3d::{BrickKey, BrickMesh, BrickVolume};
use std::env;
use std::fs;
use std::path::PathBuf;

type Vec3 = [f32; 3];

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: Vec3) -> Vec3 {
    let l = dot(a, a).sqrt().max(1e-6);
    [a[0] / l, a[1] / l, a[2] / l]
}

fn rasterize_panel(
    meshes: &[BrickMesh],
    pw: usize,
    ph: usize,
    mode: u8, // 0=lit, 1=normal, 2=depth
) -> Vec<u8> {
    let mut rgb = vec![0u8; pw * ph * 3];
    let mut zbuf = vec![f32::INFINITY; pw * ph];

    // Sky/clear gradient
    for y in 0..ph {
        let t = y as f32 / ph.max(1) as f32;
        for x in 0..pw {
            let o = (y * pw + x) * 3;
            if mode == 0 {
                rgb[o] = (20.0 + t * 28.0) as u8;
                rgb[o + 1] = (32.0 + t * 44.0) as u8;
                rgb[o + 2] = (58.0 + t * 68.0) as u8;
            } else {
                rgb[o] = 14;
                rgb[o + 1] = 16;
                rgb[o + 2] = 24;
            }
        }
    }

    let eye = [38.0f32, -8.0, 36.0];
    let target = [16.0f32, 12.0, 8.0];
    let fwd = norm(sub(target, eye));
    let right = norm(cross(fwd, [0.0, -1.0, 0.0]));
    let up = cross(right, fwd);
    let focal = pw as f32 * 0.92;
    let sun = norm([0.55, -0.78, 0.42]);

    let project = |p: Vec3| -> Option<(f32, f32, f32)> {
        let rel = sub(p, eye);
        let cz = dot(rel, fwd);
        if cz <= 0.5 {
            return None;
        }
        let cx = dot(rel, right);
        let cy = dot(rel, up);
        Some((pw as f32 * 0.5 + (cx / cz) * focal, ph as f32 * 0.5 - (cy / cz) * focal, cz))
    };

    for mesh in meshes {
        for tri in mesh.indices.chunks_exact(3) {
            let v0 = mesh.vertices[tri[0] as usize];
            let v1 = mesh.vertices[tri[1] as usize];
            let v2 = mesh.vertices[tri[2] as usize];
            let n = mesh.normals[tri[0] as usize];
            let (Some(p0), Some(p1), Some(p2)) = (project(v0), project(v1), project(v2)) else { continue };

            let area = (p1.0 - p0.0) * (p2.1 - p0.1) - (p2.0 - p0.0) * (p1.1 - p0.1);
            if area.abs() < 0.05 {
                continue;
            }

            let min_x = p0.0.min(p1.0).min(p2.0).floor().max(0.0) as i32;
            let max_x = p0.0.max(p1.0).max(p2.0).ceil().min(pw as f32 - 1.0) as i32;
            let min_y = p0.1.min(p1.1).min(p2.1).floor().max(0.0) as i32;
            let max_y = p0.1.max(p1.1).max(p2.1).ceil().min(ph as f32 - 1.0) as i32;

            let y_avg = (v0[1] + v1[1] + v2[1]) / 3.0;
            let base = if y_avg < 10.0 {
                [108.0f32, 168.0, 92.0]
            } else if y_avg < 15.0 {
                [152.0, 146.0, 134.0]
            } else {
                [92.0, 102.0, 122.0]
            };
            let ndl = dot(n, sun).max(0.0);
            let hemi = 0.24 + (0.5 - n[1] * 0.5) * 0.22;

            for py in min_y..=max_y {
                for px in min_x..=max_x {
                    let fx = px as f32 + 0.5;
                    let fy = py as f32 + 0.5;
                    let w0 = ((p1.0 - fx) * (p2.1 - fy) - (p2.0 - fx) * (p1.1 - fy)) / area;
                    let w1 = ((p2.0 - fx) * (p0.1 - fy) - (p0.0 - fx) * (p2.1 - fy)) / area;
                    let w2 = 1.0 - w0 - w1;
                    if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                        let z = w0 * p0.2 + w1 * p1.2 + w2 * p2.2;
                        let idx = py as usize * pw + px as usize;
                        if z < zbuf[idx] {
                            zbuf[idx] = z;
                            let o = idx * 3;
                            match mode {
                                0 => {
                                    let fog = ((z - 22.0) / 48.0).clamp(0.0, 0.55);
                                    let shade = hemi + ndl * 0.85;
                                    let r = (base[0] * shade) * (1.0 - fog) + 32.0 * fog;
                                    let g = (base[1] * shade) * (1.0 - fog) + 46.0 * fog;
                                    let b = (base[2] * shade) * (1.0 - fog) + 74.0 * fog;
                                    rgb[o] = r.clamp(0.0, 255.0) as u8;
                                    rgb[o + 1] = g.clamp(0.0, 255.0) as u8;
                                    rgb[o + 2] = b.clamp(0.0, 255.0) as u8;
                                }
                                1 => {
                                    rgb[o] = ((n[0] * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
                                    rgb[o + 1] = ((n[1] * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
                                    rgb[o + 2] = ((n[2] * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
                                }
                                _ => {
                                    let d = (1.0 - ((z - 16.0) / 46.0)).clamp(0.0, 1.0);
                                    let v = (d * 245.0) as u8;
                                    rgb[o] = v;
                                    rgb[o + 1] = v;
                                    rgb[o + 2] = (v as u16 + 10).min(255) as u8;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let _ = add(eye, scale(fwd, 1.0));
    rgb
}

fn main() {
    let out_dir = PathBuf::from(
        env::args()
            .nth(1)
            .unwrap_or_else(|| "D:/eidolith-infinitum/evidence".into()),
    );
    fs::create_dir_all(&out_dir).expect("create out dir");

    let desc = WorldDescriptor::new(Size::Tiny, 20261220, ModifierFlags::FAULT_SEASON);
    let mut vol = BrickVolume::new(desc);

    // Sculpt a terraced 3D canyon across two adjacent bricks x=[0..32) and carve a cross-brick tunnel
    for z in 0i32..16 {
        for x in 0i32..32 {
            let ridge = 12 - ((x - 16).abs() / 3) + ((z - 8).abs() / 4);
            for y in 0i32..16 {
                vol.edit(x, y, z, if y >= ridge { 100 } else { -100 });
            }
        }
    }
    for x in 10..22 {
        for y in 12..15 {
            for z in 5..11 {
                vol.edit(x, y, z, -100);
            }
        }
    }

    // Round-trip persistent edits through EU3D v1
    let saved = vol.serialize_edits();
    let mut vol_loaded = BrickVolume::new(desc);
    let loaded_count = vol_loaded.deserialize_edits(&saved).expect("reload EU3D");
    assert_eq!(loaded_count, vol.edits.len());

    let m0 = vol_loaded.extract_brick_mesh(BrickKey { bx: 0, by: 0, bz: 0 });
    let m1 = vol_loaded.extract_brick_mesh(BrickKey { bx: 1, by: 0, bz: 0 });
    let meshes = [m0, m1];

    let pw = 256usize;
    let ph = 192usize;
    let pad = 4usize;
    let sw = pw * 3 + pad * 4;
    let sh = ph + pad * 2;
    let mut canvas = vec![12u8; sw * sh * 3];

    for (i, mode) in [0u8, 1u8, 2u8].into_iter().enumerate() {
        let panel = rasterize_panel(&meshes, pw, ph, mode);
        let ox = pad + i * (pw + pad);
        for y in 0..ph {
            for x in 0..pw {
                let si = (y * pw + x) * 3;
                let di = ((pad + y) * sw + (ox + x)) * 3;
                canvas[di] = panel[si];
                canvas[di + 1] = panel[si + 1];
                canvas[di + 2] = panel[si + 2];
            }
        }
    }

    let out_path = out_dir.join("universalis_3d_triptych.ppm");
    let mut ppm = format!("P6\n{} {}\n255\n", sw, sh).into_bytes();
    ppm.extend_from_slice(&canvas);
    fs::write(&out_path, ppm).expect("write triptych ppm");

    let tris = (meshes[0].indices.len() + meshes[1].indices.len()) / 3;
    println!("UNIVERSALIS_3D_LAB_PASS bricks=2 edits={} triangles={} size={}x{}", loaded_count, tris, sw, sh);
}
