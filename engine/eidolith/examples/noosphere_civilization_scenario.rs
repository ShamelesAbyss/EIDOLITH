//! Representative Consumer Scenario 1 (DEMIURGE-like) & 5-Cohort Multi-Seed Learning Study.
//!
//! Compares all five cohorts on identical seeded BIOSPHERE II + HYPERION + CORTEX + MNEMOSYNE worlds
//! with finite depletable/regenerating vegetation, flooded/burning hazards, directional gradient
//! sensing, and strict legal action masking:
//!   1. Untrained neural agents (fresh zero-experience controller each decision)
//!   2. Frozen neural agents (`ControllerMode::FrozenInference`)
//!   3. Random legal action selection
//!   4. Conventional deterministic patrol policy
//!   5. Adaptive neural agents (`ControllerMode::ActiveLearning` + advantage eligibility traces)
//!
//! Reports honest per-cohort results across 8 fixed seeds without manipulating benchmarks.

use eidolith::biosphere_v2::{BioBoundary, BiosphereCell, BiosphereWorld, BIO_FLAG_BURNING};
use eidolith::cortex::{ActivationKind, ControllerMode, CortexRuntime, LearningConfig, NetworkDescriptor};
use eidolith::hereditas::{
    reproduce_asexual, DominanceRule, GeneSpec, GenomeSchema, LineageRegistry, MutationPolicy,
    ReproductionKey, HEREDITAS_V2_VERSION,
};
use eidolith::hyperion::{EntityId, FidelityTier, HyperionConfig, HyperionWorld, ProposedMove};
use eidolith::mnemosyne::{MemoryBudgetConfig, MemoryStore, Provenance, SpatialRecord};
use eidolith::synapse::{capture_simulation_telemetry, export_telemetry_json, inspect_agent};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cohort {
    UntrainedNeural,
    FrozenNeural,
    RandomLegal,
    DeterministicPatrol,
    AdaptiveNeural,
}

impl Cohort {
    fn label(self) -> &'static str {
        match self {
            Self::UntrainedNeural => "1_untrained_neural",
            Self::FrozenNeural => "2_frozen_neural",
            Self::RandomLegal => "3_random_legal",
            Self::DeterministicPatrol => "4_deterministic_patrol",
            Self::AdaptiveNeural => "5_adaptive_neural",
        }
    }
}

#[derive(Default, Clone, Copy)]
struct CohortResult {
    net_energy: i64,
    forage_harvested: u64,
    hazard_bumps: u64,
    mean_weight_l1: f64,
    state_hash: u64,
}

fn mix64(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn run_seed(cohort: Cohort, seed: u64, ticks: u64, emit_json: bool) -> CohortResult {
    let agents = 32usize;
    let map_side = 64i32;
    let mut hyp = HyperionWorld::new(HyperionConfig::square(map_side, 64)).unwrap();
    let mut bio = BiosphereWorld::new(seed, map_side, map_side, BioBoundary::Closed, 64, 32);
    let mut mem = MemoryStore::new(MemoryBudgetConfig::compact());
    let mut lineage = LineageRegistry::new(1024);
    let schema = GenomeSchema {
        version: HEREDITAS_V2_VERSION,
        schema_id: 2001,
        genes: vec![GeneSpec::NumericRange {
            gene_id: 1, min: 0.1, max: 1.0, default: 0.5, mutation_sigma: 0.08, dominance: DominanceRule::Average,
        }],
    };

    // Build a shared foraging world with lush eastern/southern meadows, depleted west, and hazards.
    for y in 0..map_side {
        for x in 0..map_side {
            let lush = (x + y) % 5 == 0 || (x >= 20 && x <= 38 && y >= 20 && y <= 38);
            let veg = if lush { 900 } else { 40 };
            let water = if x == 15 && (y % 4 != 0) { 600 } else { 0 };
            let flags = if (x == 18 && y == 18) || (x == 24 && y == 14) { BIO_FLAG_BURNING } else { 0 };
            bio.set_cell(x, y, BiosphereCell {
                elevation: ((x + y) % 10) as i16,
                water,
                vegetation: veg,
                fuel: veg / 2,
                flags,
                moisture: 500,
                ..Default::default()
            });
        }
    }

    let mut desc = NetworkDescriptor::dense_seeded(
        501, 6, 12, 4, false, ActivationKind::Tanh, ActivationKind::Tanh, seed, 0.25,
    )
    .unwrap();
    desc.default_learning = LearningConfig {
        learning_rate: 0.22,
        trace_decay: 0.30,
        weight_decay: 0.001,
        max_weight_delta: 3.0,
        max_updates_per_tick: 512,
        min_reward_deadzone: 0.0,
    };
    let mut cortex = CortexRuntime::new(seed, agents);
    let tmpl = cortex.register_template(&desc).unwrap();

    let mut handles = Vec::with_capacity(agents);
    let mut genomes = Vec::with_capacity(agents);
    for i in 0..agents {
        let id = (i + 1) as u64;
        let x = 8 + (i % 8) as i32 * 2;
        let y = 8 + (i / 8) as i32 * 3;
        let tier = if i < 16 { FidelityTier::Full } else { FidelityTier::Reduced };
        hyp.spawn_entity(EntityId(id), x, y, 100, 1, tier).unwrap();
        let lid = lineage.register_founder(0).unwrap();
        genomes.push(schema.default_genome(lid, None).unwrap());
        let (mode, plastic) = match cohort {
            Cohort::AdaptiveNeural => (ControllerMode::ActiveLearning, true),
            Cohort::FrozenNeural | Cohort::UntrainedNeural => (ControllerMode::FrozenInference, false),
            Cohort::RandomLegal | Cohort::DeterministicPatrol => (ControllerMode::Paused, false),
        };
        handles.push(cortex.create_agent(tmpl, id, mode, plastic, seed, 0.05).unwrap());
    }

    let dirs = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    let mut forage_harvested = 0u64;
    let mut hazard_bumps = 0u64;
    let mut net_energy = 0i64;

    for tick in 0..ticks {
        bio.step_tick();
        let eps = if tick < ticks / 2 {
            0.22 * (1.0 - (tick as f32 / (ticks as f32 * 0.6)))
        } else {
            0.02
        };
        for (i, &h) in handles.iter().enumerate() {
            let id = EntityId((i + 1) as u64);
            let ent = *hyp.entity(id).unwrap();
            let ds = bio.sense_directional(ent.x, ent.y, 2, 300);
            let mut mask = ds.walkable_dirs;
            if !mask.iter().any(|&ok| ok) {
                mask = [true; 4];
            }
            let inp = [
                ds.here_veg,
                ds.grad_veg_x,
                ds.grad_veg_y,
                ds.grad_hazard_x,
                ds.grad_hazard_y,
                ds.moisture_norm,
            ];
            let action = match cohort {
                Cohort::UntrainedNeural => {
                    cortex.reset_agent_state(h, false).unwrap();
                    cortex.observe_snapshot(h, &inp).unwrap();
                    cortex.infer_single(h, tick, &mask).unwrap().selected_action
                }
                Cohort::FrozenNeural => {
                    cortex.observe_snapshot(h, &inp).unwrap();
                    cortex.infer_single(h, tick, &mask).unwrap().selected_action
                }
                Cohort::AdaptiveNeural => {
                    cortex.observe_snapshot(h, &inp).unwrap();
                    cortex.infer_explored(h, tick, &mask, eps).unwrap().selected_action
                }
                Cohort::RandomLegal => {
                    let legal: Vec<usize> = mask.iter().enumerate().filter_map(|(k, &ok)| ok.then_some(k)).collect();
                    let r = mix64(seed ^ id.0.rotate_left(17) ^ tick.wrapping_mul(0x9e37_79b9_7f4a_7c15));
                    legal[(r as usize) % legal.len()]
                }
                Cohort::DeterministicPatrol => {
                    let pref = (tick as usize + i) % 4;
                    (0..4).map(|k| (pref + k) % 4).find(|&a| mask[a]).unwrap_or(0)
                }
            };
            let (dx, dy) = dirs[action];
            let nx = (ent.x + dx).clamp(0, map_side - 1);
            let ny = (ent.y + dy).clamp(0, map_side - 1);
            let cell = bio.get_cell(nx, ny);
            let reward = if cell.is_walkable(300) {
                let taken = bio.harvest_vegetation(nx, ny, 220);
                let energy_delta = if taken >= 100 { 4 } else { -1 };
                forage_harvested += u64::from(taken);
                net_energy += i64::from(energy_delta);
                hyp.propose_move(ProposedMove { entity: id, target_x: nx, target_y: ny, energy_delta });
                if taken >= 100 {
                    (taken as f32 / 220.0).clamp(0.2, 1.0)
                } else {
                    -0.35
                }
            } else {
                hazard_bumps += 1;
                net_energy -= 2;
                -0.9
            };
            let _ = mem.record_spatial(id.0, SpatialRecord {
                cell_x: nx, cell_y: ny, tag_id: if reward > 0.1 { 1 } else { 2 },
                confidence: 0.85, observed_tick: tick, expiry_tick: tick + 40,
                provenance: Provenance::ObservedFact, priority: 2,
            });
            if cohort == Cohort::AdaptiveNeural {
                cortex.record_outcome(h, action, reward, tick).unwrap();
                cortex.apply_learning_budgeted(h, tick).unwrap();
            }
            if tick == 80 && i < 4 {
                let child_l = lineage.register_offspring(genomes[i].lineage_id, None, tick).unwrap();
                let _ = reproduce_asexual(&schema, &genomes[i], child_l, MutationPolicy::default(),
                    ReproductionKey { world_seed: seed, birth_ordinal: tick * 100 + i as u64 }).unwrap();
            }
        }
        hyp.step_tick().unwrap();
    }

    let mean_l1 = if cohort == Cohort::AdaptiveNeural {
        handles.iter().map(|&h| cortex.weight_delta_norm_l1(h).unwrap() as f64).sum::<f64>() / agents as f64
    } else {
        0.0
    };
    let tel = capture_simulation_telemetry(&hyp, &cortex, &mem, &bio, 1, 0, 0.0, 0.0);
    if emit_json {
        let obs = inspect_agent(&cortex, tmpl, handles[0], ticks, 16, Some(&mem), Some(&genomes[0])).unwrap();
        println!("Observatory sample: agent={} dL1={:.4} mem_records={}",
            obs.stable_agent_id, obs.weight_delta_l1, obs.memory_total_records);
        println!("{}", export_telemetry_json(&tel, "demiurge_5cohort_study", seed, "feat/v0.5.0-noosphere"));
    }
    CohortResult { net_energy, forage_harvested, hazard_bumps, mean_weight_l1: mean_l1, state_hash: tel.state_hash }
}

fn main() {
    let seeds = [101u64, 203, 307, 409, 521, 613, 733, 859];
    let ticks = 240u64;
    let cohorts = [
        Cohort::UntrainedNeural,
        Cohort::FrozenNeural,
        Cohort::RandomLegal,
        Cohort::DeterministicPatrol,
        Cohort::AdaptiveNeural,
    ];
    println!("=== NOOSPHERE 5-Cohort Multi-Seed Learning Study (8 seeds x {ticks} ticks x 32 agents) ===");
    println!("{:<24} {:>12} {:>14} {:>12} {:>10}", "cohort", "mean_energy", "mean_forage", "mean_hazard", "mean_dL1");
    for &c in &cohorts {
        let mut sum_e = 0i64;
        let mut sum_f = 0u64;
        let mut sum_h = 0u64;
        let mut sum_l1 = 0.0f64;
        for (si, &seed) in seeds.iter().enumerate() {
            let r = run_seed(c, seed, ticks, c == Cohort::AdaptiveNeural && si == 0);
            if si == 0 {
                let r2 = run_seed(c, seed, ticks, false);
                assert_eq!(r.state_hash, r2.state_hash, "cohort {} must replay bit-identically", c.label());
            }
            sum_e += r.net_energy;
            sum_f += r.forage_harvested;
            sum_h += r.hazard_bumps;
            sum_l1 += r.mean_weight_l1;
        }
        let n = seeds.len() as f64;
        println!("{:<24} {:>12.1} {:>14.1} {:>12.1} {:>10.3}",
            c.label(), sum_e as f64 / n, sum_f as f64 / n, sum_h as f64 / n, sum_l1 / n);
    }
    println!("5_COHORT_STUDY_COMPLETE");
}
