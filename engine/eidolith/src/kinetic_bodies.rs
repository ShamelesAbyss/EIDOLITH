//! KINETICS 2D — Deterministic rigid-body spine with swept CCD, fluid buoyancy,
//! vertical stack solver, and Resonance impact event emission.
//!
//! Pure safe Rust (`#![forbid(unsafe_code)]`), zero external dependencies, MSRV 1.70+.

use crate::resonance_acoustics::ImpactTrigger;
use crate::worldforge::cosmogenesis::materials::CosmoMatter;

/// Collision shape supported by the deterministic 2D rigid-body solver.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape2D {
    Aabb { half_w: f32, half_h: f32 },
    Circle { radius: f32 },
}

impl Shape2D {
    pub fn half_extents(self) -> (f32, f32) {
        match self {
            Shape2D::Aabb { half_w, half_h } => (half_w.max(0.05), half_h.max(0.05)),
            Shape2D::Circle { radius } => {
                let r = radius.max(0.05);
                (r, r)
            }
        }
    }
}

/// Deterministic 2D rigid body in world-tile units (`+Y` downward).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RigidBody2D {
    pub id: u64,
    pub shape: Shape2D,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub mass: f32,
    pub restitution: f32,
    pub friction: f32,
    pub on_ground: bool,
    pub submerged: bool,
}

/// Collision event emitted by `step_bodies_2d`, convertible directly into Resonance audio triggers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KineticContactEvent {
    pub body_id: u64,
    pub matter: CosmoMatter,
    pub impact_speed: f32,
    pub contact_x: i32,
    pub contact_y: i32,
}

impl KineticContactEvent {
    pub fn to_impact_trigger(
        self,
        listener_x: i32,
        listener_y: i32,
        seed: u64,
    ) -> ImpactTrigger {
        ImpactTrigger {
            matter: self.matter,
            speed: self.impact_speed,
            source_x: self.contact_x,
            source_y: self.contact_y,
            listener_x,
            listener_y,
            seed: seed ^ self.body_id.wrapping_mul(0x9E37_79B9_7F4A_7C15),
        }
    }
}

fn is_solid(matter: CosmoMatter) -> bool {
    !matches!(
        matter,
        CosmoMatter::Air
            | CosmoMatter::Water
            | CosmoMatter::Steam
            | CosmoMatter::Smoke
            | CosmoMatter::Oil
            | CosmoMatter::Corrosive
            | CosmoMatter::Lava
    )
}

fn is_liquid(matter: CosmoMatter) -> bool {
    matches!(matter, CosmoMatter::Water | CosmoMatter::Oil | CosmoMatter::Corrosive)
}

/// Advance a slice of `RigidBody2D` by one fixed timestep `dt` (seconds) using
/// sub-stepped swept CCD against solid tiles, fluid buoyancy in liquids, and
/// iterative vertical stacking between bodies.
pub fn step_bodies_2d(
    bodies: &mut [RigidBody2D],
    dt: f32,
    gravity_y: f32,
    mut sample_matter: impl FnMut(i32, i32) -> CosmoMatter,
) -> Vec<KineticContactEvent> {
    let mut events = Vec::new();
    let clamped_dt = dt.clamp(0.0, 0.05);
    if clamped_dt <= 0.0 {
        return events;
    }

    for body in bodies.iter_mut() {
        let (hw, hh) = body.shape.half_extents();
        let center_m = sample_matter(body.x.floor() as i32, body.y.floor() as i32);
        let in_liquid = is_liquid(center_m);
        body.submerged = in_liquid;

        // Gravity + Archimedes-style upward buoyancy & quadratic-lite drag in liquid
        body.vy += gravity_y * clamped_dt;
        if in_liquid {
            let density_ratio = 1.65 / body.mass.max(0.25);
            body.vy -= gravity_y * density_ratio * clamped_dt;
            let drag = (1.0 - 4.0 * clamped_dt).clamp(0.5, 1.0);
            body.vx *= drag;
            body.vy *= drag;
        }

        // Sub-step so no single swept increment moves more than 0.25 tile (anti-tunneling CCD!).
        let disp = (body.vx.abs() * clamped_dt).max(body.vy.abs() * clamped_dt);
        let substeps = ((disp / 0.25).ceil() as usize).clamp(1, 256);
        let sdt = clamped_dt / (substeps as f32);
        body.on_ground = false;

        for _ in 0..substeps {
            // Horizontal sweep
            let next_x = body.x + body.vx * sdt;
            let edge_x = if body.vx >= 0.0 {
                (next_x + hw - 0.001).floor() as i32
            } else {
                (next_x - hw + 0.001).floor() as i32
            };
            let top_y = (body.y - hh + 0.05).floor() as i32;
            let bot_y = (body.y + hh - 0.05).floor() as i32;
            let mut hit_x: Option<CosmoMatter> = None;
            let mut hit_xy = (edge_x, top_y);
            for ty in top_y..=bot_y {
                let m = sample_matter(edge_x, ty);
                if is_solid(m) {
                    hit_x = Some(m);
                    hit_xy = (edge_x, ty);
                    break;
                }
            }
            if let Some(m) = hit_x {
                let speed = body.vx.abs();
                if speed > 1.5 {
                    events.push(KineticContactEvent {
                        body_id: body.id,
                        matter: m,
                        impact_speed: speed,
                        contact_x: hit_xy.0,
                        contact_y: hit_xy.1,
                    });
                }
                if body.vx > 0.0 {
                    body.x = edge_x as f32 - hw;
                } else {
                    body.x = (edge_x + 1) as f32 + hw;
                }
                body.vx = -body.vx * body.restitution.clamp(0.0, 0.98);
                if body.vx.abs() < 0.05 {
                    body.vx = 0.0;
                }
            } else {
                body.x = next_x;
            }

            // Vertical sweep
            let next_y = body.y + body.vy * sdt;
            let edge_y = if body.vy >= 0.0 {
                (next_y + hh - 0.001).floor() as i32
            } else {
                (next_y - hh + 0.001).floor() as i32
            };
            let left_x = (body.x - hw + 0.05).floor() as i32;
            let right_x = (body.x + hw - 0.05).floor() as i32;
            let mut hit_y: Option<CosmoMatter> = None;
            let mut hit_yy = (left_x, edge_y);
            for tx in left_x..=right_x {
                let m = sample_matter(tx, edge_y);
                if is_solid(m) {
                    hit_y = Some(m);
                    hit_yy = (tx, edge_y);
                    break;
                }
            }
            if let Some(m) = hit_y {
                let speed = body.vy.abs();
                if speed > 1.5 {
                    events.push(KineticContactEvent {
                        body_id: body.id,
                        matter: m,
                        impact_speed: speed,
                        contact_x: hit_yy.0,
                        contact_y: hit_yy.1,
                    });
                }
                if body.vy >= 0.0 {
                    body.y = edge_y as f32 - hh;
                    body.on_ground = true;
                    let fric = (1.0 - body.friction.clamp(0.0, 1.0) * 6.0 * sdt).clamp(0.0, 1.0);
                    body.vx *= fric;
                } else {
                    body.y = (edge_y + 1) as f32 + hh;
                }
                let bounce = -body.vy * body.restitution.clamp(0.0, 0.98);
                body.vy = if bounce.abs() < 0.25 { 0.0 } else { bounce };
            } else {
                body.y = next_y;
            }
        }
    }

    // Deterministic body-vs-body overlap resolution (4 passes for stable vertical stacks).
    let n = bodies.len();
    for _ in 0..4 {
        for i in 0..n {
            for j in (i + 1)..n {
                let (hwi, hhi) = bodies[i].shape.half_extents();
                let (hwj, hhj) = bodies[j].shape.half_extents();
                let dx = bodies[j].x - bodies[i].x;
                let dy = bodies[j].y - bodies[i].y;
                let overlap_x = (hwi + hwj) - dx.abs();
                let overlap_y = (hhi + hhj) - dy.abs();
                if overlap_x > 0.0 && overlap_y > 0.0 {
                    if overlap_y <= overlap_x {
                        let sign = if dy >= 0.0 { 1.0 } else { -1.0 };
                        // Lower body supported by ground absorbs less shift for rock-solid stacks.
                        let (lower_idx, upper_idx) = if sign > 0.0 { (j, i) } else { (i, j) };
                        if bodies[lower_idx].on_ground {
                            bodies[upper_idx].y -= overlap_y;
                            if bodies[upper_idx].vy > 0.0 {
                                bodies[upper_idx].vy = 0.0;
                            }
                            bodies[upper_idx].on_ground = true;
                        } else {
                            let half = overlap_y * 0.5;
                            bodies[i].y -= sign * half;
                            bodies[j].y += sign * half;
                            let avg_vy = (bodies[i].vy + bodies[j].vy) * 0.5;
                            bodies[i].vy = avg_vy;
                            bodies[j].vy = avg_vy;
                        }
                    } else {
                        let sign = if dx >= 0.0 { 1.0 } else { -1.0 };
                        let half = overlap_x * 0.5;
                        bodies[i].x -= sign * half;
                        bodies[j].x += sign * half;
                    }
                }
            }
        }
    }

    events
}
