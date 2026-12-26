//! Operation Leviathan benchmark suite measuring honest CPU simulation timings across
//! escalating entity counts, projectile storms, boss encounters, living terrain, LUMEN II
//! particles + RGB lighting, and parallel determinism.

use eidolith::boss_engine::{
    BossActor2D, BossAttackSpec, BossPart, BossPartKind, BossRigKind, PhaseSpec,
};
use eidolith::combat::Element;
use eidolith::ecosystem::{
    EcoEntityDesc, EcosystemWorld2D, LocomotionKind, NoiseImpulse, SpeciesRole,
};
use eidolith::kinetics_v2::{TerrainQuery2D, TileSurface2D};
use eidolith::living_terrain::LivingTerrainWorld2D;
use eidolith::lumen_v2::{
    LocalLightSource2D, LumenLightGrid2D, LumenParticleSystem2D, LumenQualityPreset, WeatherKind,
};
use eidolith::parallel::{map_indexed_deterministic, ParallelConfig};
use eidolith::projectiles::{
    spawn_formation, ProjectileFormation, ProjectileKind, ProjectileSpec, ProjectileTarget2D,
    ProjectileWorld2D,
};
use eidolith::worldforge::cosmogenesis::materials::CosmoMatter;
use std::time::Instant;

struct OpenTerrain;
impl TerrainQuery2D for OpenTerrain {
    fn surface(&self, _tx: i32, ty: i32) -> TileSurface2D {
        if ty >= 40 {
            TileSurface2D::Solid
        } else {
            TileSurface2D::Empty
        }
    }
}

fn percentiles(samples: &mut [f64]) -> (f64, f64, f64, f64) {
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
    let n = samples.len().max(1);
    let p = |q: f64| samples[((q * (n - 1) as f64) as usize).min(n - 1)];
    (p(0.50), p(0.95), p(0.99), samples[n - 1])
}

fn main() {
    let terrain = OpenTerrain;
    println!("=== EIDOLITH v0.4.0 LEVIATHAN CPU BENCHMARKS (release) ===");

    // 1. Escalating Ecosystem Entity Counts: 100 / 250 / 500 / 1000
    for count in [100usize, 250, 500, 1000] {
        let mut eco = EcosystemWorld2D::new(count + 16, 256);
        for i in 0..count {
            let ring = (i % 4) as f32;
            let dist = match i % 4 {
                0 => 14.0,
                1 => 58.0,
                2 => 140.0,
                _ => 280.0,
            };
            let ang = i as f32 * 0.37;
            eco.spawn(EcoEntityDesc {
                id: i as u32 + 10,
                species_id: (i % 40) as u16,
                faction: 1,
                pack_id: (i / 5) as u16 + 1,
                role: if i % 4 == 0 {
                    SpeciesRole::Prey
                } else {
                    SpeciesRole::PackHunter
                },
                locomotion: match i % 6 {
                    0 => LocomotionKind::Ground,
                    1 => LocomotionKind::Flight,
                    2 => LocomotionKind::Aquatic,
                    3 => LocomotionKind::Burrow,
                    4 => LocomotionKind::Climb,
                    _ => LocomotionKind::LargeBoss,
                },
                x: ang.cos() * dist + ring,
                y: ang.sin() * (dist * 0.25),
                hp: 50.0,
                max_hp: 50.0,
                move_speed: 4.0,
                vision_range: 18.0,
                vision_half_arc_cos: 0.2,
                hearing_range: 14.0,
                attack_range: 2.0,
                territory_radius: 18.0,
            });
        }
        let noise = [NoiseImpulse {
            x: 0.0,
            y: 0.0,
            loudness: 1.2,
            source_id: 1,
            faction: 0,
        }];
        let mut times = Vec::with_capacity(240);
        for _ in 0..240 {
            let t0 = Instant::now();
            eco.step(1.0 / 60.0, 0.0, 0.0, 1, 0, &noise, &terrain);
            times.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
        }
        let (p50, p95, p99, max) = percentiles(&mut times);
        println!(
            "eco_tiered_{count:4}: p50={p50:7.1}us  p95={p95:7.1}us  p99={p99:7.1}us  max={max:7.1}us"
        );
    }

    // 2. Simultaneous Projectile Storms: 250 / 500 / 1000 / 2000 / 4000
    let targets: Vec<ProjectileTarget2D> = (0..64)
        .map(|i| ProjectileTarget2D {
            id: 1000 + i,
            faction: 1,
            x: (i as f32 - 32.0) * 1.6,
            y: ((i * 3) as f32 % 18.0) - 9.0,
            half_w: 0.45,
            half_h: 0.7,
            shield_active: (i % 7) == 0,
            parry_active: false,
            shield_dir_x: -1.0,
            shield_dir_y: 0.0,
            shield_half_arc_cos: 0.3,
            melee_deflect_active: false,
            alive: true,
        })
        .collect();
    for count in [250usize, 500, 1000, 2000, 4000] {
        let mut pw = ProjectileWorld2D::new(count.max(64));
        let base = ProjectileSpec::preset(ProjectileKind::BossPatternOrb, 1, 0, 0.0, 0.0, 0.0, 0.0);
        spawn_formation(
            &mut pw,
            ProjectileFormation::RadialBurst {
                count: count as u16,
                speed: 14.0,
                phase_rad: 0.0,
            },
            base,
            0.0,
            -20.0,
        );
        let mut times = Vec::with_capacity(120);
        for _ in 0..120 {
            let t0 = Instant::now();
            pw.step(1.0 / 60.0, &terrain, &targets);
            times.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
            if pw.active_count() < count / 2 {
                let missing = (count - pw.active_count()) as u16;
                spawn_formation(
                    &mut pw,
                    ProjectileFormation::RadialBurst {
                        count: missing,
                        speed: 14.0,
                        phase_rad: 0.3,
                    },
                    base,
                    0.0,
                    -20.0,
                );
            }
        }
        let (p50, p95, p99, max) = percentiles(&mut times);
        println!(
            "proj_storm_{count:4}: p50={p50:7.1}us  p95={p95:7.1}us  p99={p99:7.1}us  max={max:7.1}us"
        );
    }

    // 3. Multi-segment Boss Encounter
    let mut boss = BossActor2D::new(
        900,
        BossRigKind::SubterraneanSpline,
        0.0,
        0.0,
        5000.0,
        vec![PhaseSpec {
            phase_index: 0,
            hp_ratio_threshold: 1.0,
            speed_mult: 1.0,
            cooldown_mult: 1.0,
            enraged: false,
            attack_mask: u32::MAX,
        }],
        vec![BossAttackSpec {
            id: 0,
            min_range: 0.0,
            max_range: 40.0,
            telegraph_ticks: 24,
            active_ticks: 8,
            recovery_opening_ticks: 30,
            element: Element::Void,
            formation: ProjectileFormation::RadialBurst {
                count: 16,
                speed: 12.0,
                phase_rad: 0.0,
            },
            projectile_kind: ProjectileKind::BossPatternOrb,
            summons_count: 2,
            arena_hazard_code: 1,
        }],
    );
    for p in 0..8u32 {
        boss.add_part(BossPart {
            id: p + 1,
            kind: BossPartKind::BodySegment,
            offset_x: 0.0,
            offset_y: 0.0,
            world_x: 0.0,
            world_y: 0.0,
            half_w: 0.9,
            half_h: 0.9,
            hp: 400.0,
            max_hp: 400.0,
            armor_flat: 4.0,
            damage_mult: 1.0,
            parent_guard_part: None,
            disables_attack_mask: 0,
            segment_index: Some(p as usize),
            broken: false,
        });
    }
    let mut boss_times = Vec::with_capacity(300);
    for _ in 0..300 {
        let t0 = Instant::now();
        boss.step(1.0 / 60.0, 12.0, 4.0, false);
        boss_times.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
    }
    let (bp50, bp95, bp99, bmax) = percentiles(&mut boss_times);
    println!(
        "boss_seg_10_rig: p50={bp50:7.1}us  p95={bp95:7.1}us  p99={bp99:7.1}us  max={bmax:7.1}us"
    );

    // 4. Living Terrain: Multiple Flowing Reservoirs + Sand Collapse + Lava Reactions
    let mut lt = LivingTerrainWorld2D::new(16);
    for bx in [0, 32, 64, 500_000] {
        for x in (bx - 6)..=(bx + 6) {
            lt.set_matter(x, 208, CosmoMatter::Stone, true);
        }
        for x in (bx - 4)..=(bx + 4) {
            lt.set_matter(x, 204, CosmoMatter::Water, false);
            lt.set_matter(x, 200, CosmoMatter::Sand, false);
        }
        lt.set_matter(bx + 2, 206, CosmoMatter::Lava, false);
    }
    let mut lt_times = Vec::with_capacity(200);
    for _ in 0..200 {
        let t0 = Instant::now();
        let _ = lt.step();
        lt_times.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
    }
    let (lp50, lp95, lp99, lmax) = percentiles(&mut lt_times);
    println!(
        "living_terrain : p50={lp50:7.1}us  p95={lp95:7.1}us  p99={lp99:7.1}us  max={lmax:7.1}us"
    );

    // 5. LUMEN II: 8192 particles + 64x36 RGB lighting grid
    let mut ps = LumenParticleSystem2D::new(8192);
    for _ in 0..64 {
        ps.emit_impact_sparks(20.0, 15.0, 128, [1.0, 0.7, 0.25, 1.0], true);
    }
    ps.emit_weather(WeatherKind::Rain, 32.0, 18.0, 64.0, 200, |_, _| false);
    let mut lgrid = LumenLightGrid2D::new(64, 36);
    let lights = [
        LocalLightSource2D { x: 16.0, y: 12.0, r: 255, g: 165, b: 64, intensity: 1.0, radius: 14.0, flicker_amp: 0.08, phase: 0.0 },
        LocalLightSource2D { x: 42.0, y: 18.0, r: 90, g: 190, b: 255, intensity: 0.9, radius: 14.0, flicker_amp: 0.05, phase: 1.2 },
    ];
    let mut quad_floats = Vec::with_capacity(8192 * 16);
    let mut quad_flags = Vec::with_capacity(8192);
    let mut lm_times = Vec::with_capacity(120);
    for t in 0..120 {
        let t0 = Instant::now();
        lgrid.rebuild(0, 0, &lights, t as f32 / 60.0, LumenQualityPreset::Ultra, |_, y| {
            if y > 26 { CosmoMatter::Stone } else { CosmoMatter::Air }
        });
        ps.step(1.0 / 60.0);
        quad_floats.clear();
        quad_flags.clear();
        let _ = ps.encode_quads(0.0, 0.0, 24.0, 8192, &mut quad_floats, &mut quad_flags);
        lm_times.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
    }
    let (mp50, mp95, mp99, mmax) = percentiles(&mut lm_times);
    println!(
        "lumen2_8192+rgb: p50={mp50:7.1}us  p95={mp95:7.1}us  p99={mp99:7.1}us  max={mmax:7.1}us"
    );

    // 6. Parallel deterministic work scaling (1 thread vs 8 threads)
    let work: Vec<u64> = (0..16_384).collect();
    let eval = |i: usize, &v: &u64| {
        let mut x = v ^ (i as u64);
        for _ in 0..64 {
            x = x.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(17) ^ 0xBF58_476D_1CE4_E5B9;
        }
        x
    };
    let t1 = Instant::now();
    let r1 = map_indexed_deterministic(&work, ParallelConfig { threads: 1, min_items_for_parallel: 64 }, eval);
    let d1 = t1.elapsed().as_secs_f64() * 1_000.0;
    let t8 = Instant::now();
    let r8 = map_indexed_deterministic(&work, ParallelConfig { threads: 8, min_items_for_parallel: 64 }, eval);
    let d8 = t8.elapsed().as_secs_f64() * 1_000.0;
    assert_eq!(r1, r8, "1-thread vs 8-thread output must be bit-identical!");
    println!("parallel_determ: 1t={d1:6.3}ms  8t={d8:6.3}ms  bit_exact=true");
}
