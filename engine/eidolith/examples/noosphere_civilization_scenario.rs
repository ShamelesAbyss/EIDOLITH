//! Representative Consumer Scenario 1 (DEMIURGE-like):
//! Top-down multi-region adaptive world combining all 6 NOOSPHERE subsystems:
//! CORTEX + HYPERION + HEREDITAS + MNEMOSYNE + BIOSPHERE II + SYNAPSE.
//! Compares an adaptive neural population against a deterministic non-neural baseline.

use eidolith::biosphere_v2::{BioBoundary, BiosphereCell, BiosphereWorld};
use eidolith::cortex::{ActivationKind, ControllerMode, CortexRuntime, LearningConfig, NetworkDescriptor};
use eidolith::hereditas::{
    reproduce_asexual, DominanceRule, GeneSpec, GenomeSchema, LineageRegistry, MutationPolicy,
    ReproductionKey, HEREDITAS_V2_VERSION,
};
use eidolith::hyperion::{EntityId, FidelityTier, HyperionConfig, HyperionWorld, ProposedMove};
use eidolith::mnemosyne::{MemoryBudgetConfig, MemoryStore, Provenance, SpatialRecord};
use eidolith::synapse::{capture_simulation_telemetry, export_telemetry_json, inspect_agent};
use std::time::Instant;

fn run_cohort(neural_enabled: bool, seed: u64, ticks: u64) -> (i64, u64, f64) {
    let agents = 48usize;
    let mut hyp = HyperionWorld::new(HyperionConfig::square(512, 64)).unwrap();
    let mut bio = BiosphereWorld::new(seed, 512, 512, BioBoundary::Closed, 64, 32);
    let mut mem = MemoryStore::new(MemoryBudgetConfig::compact());
    let mut lineage = LineageRegistry::new(2048);
    let schema = GenomeSchema {
        version: HEREDITAS_V2_VERSION,
        schema_id: 2001,
        genes: vec![GeneSpec::NumericRange {
            gene_id: 1, min: 0.1, max: 1.0, default: 0.5, mutation_sigma: 0.08, dominance: DominanceRule::Average,
        }],
    };
    let mut desc = NetworkDescriptor::sparse_seeded(
        501, 6, 16, 4, 4, true, ActivationKind::Tanh, ActivationKind::Tanh, seed, 0.35,
    )
    .unwrap();
    desc.default_learning = LearningConfig {
        learning_rate: 0.15, trace_decay: 0.5, weight_decay: 0.002, max_weight_delta: 2.0,
        max_updates_per_tick: 128, min_reward_deadzone: 0.0,
    };
    let mut cortex = CortexRuntime::new(seed, agents);
    let tmpl = cortex.register_template(&desc).unwrap();

    // Seed fertile valleys and a river crossing seam x=15->16.
    for x in 10..26 {
        bio.set_cell(x, 12, BiosphereCell { elevation: (30 - x) as i16, water: if x == 15 { 450 } else { 0 }, vegetation: 800, ..Default::default() });
    }

    let mut handles = Vec::with_capacity(agents);
    let mut genomes = Vec::with_capacity(agents);
    for i in 0..agents {
        let id = (i + 1) as u64;
        let x = 8 + (i % 16) as i32;
        let y = 8 + (i / 16) as i32 * 2;
        let tier = if i < 24 { FidelityTier::Full } else { FidelityTier::Reduced };
        hyp.spawn_entity(EntityId(id), x, y, 100, 1, tier).unwrap();
        let lid = lineage.register_founder(0).unwrap();
        genomes.push(schema.default_genome(lid, None).unwrap());
        let mode = if neural_enabled { ControllerMode::ActiveLearning } else { ControllerMode::FrozenInference };
        handles.push(cortex.create_agent(tmpl, id, mode, neural_enabled, seed, 0.04).unwrap());
    }

    let t0 = Instant::now();
    let mut total_energy_gained = 0i64;
    let dirs = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    for tick in 0..ticks {
        bio.step_tick();
        for (i, &h) in handles.iter().enumerate() {
            let id = EntityId((i + 1) as u64);
            let ent = *hyp.entity(id).unwrap();
            let s = bio.sense_neighborhood(ent.x, ent.y, 1, 250);
            let inp = [s.center_elevation, s.mean_water, s.mean_vegetation, s.mean_temp_norm, s.hazard_fire_or_lava, s.walkable_ratio];
            let action = if neural_enabled {
                cortex.observe_snapshot(h, &inp).unwrap();
                cortex.infer_single(h, tick, &[true; 4]).unwrap().selected_action
            } else {
                (tick as usize + i) % 4 // simple non-neural patrol heuristic
            };
            let (dx, dy) = dirs[action];
            let nx = ent.x + dx;
            let ny = ent.y + dy;
            let cell = bio.get_cell(nx, ny);
            let walkable = cell.is_walkable(300);
            let reward = if walkable && cell.vegetation >= 400 {
                total_energy_gained += 2;
                0.8
            } else if walkable {
                0.05
            } else {
                -0.6
            };
            if walkable {
                hyp.propose_move(ProposedMove { entity: id, target_x: nx, target_y: ny, energy_delta: if reward > 0.5 { 2 } else { -1 } });
            }
            let _ = mem.record_spatial(id.0, SpatialRecord {
                cell_x: nx, cell_y: ny, tag_id: if reward > 0.5 { 1 } else { 2 },
                confidence: 0.8, observed_tick: tick, expiry_tick: tick + 40,
                provenance: Provenance::ObservedFact, priority: 2,
            });
            if neural_enabled {
                cortex.record_outcome(h, action, reward, tick).unwrap();
                cortex.apply_learning_budgeted(h, tick).unwrap();
            }
            if tick == 40 && i < 4 {
                let child_l = lineage.register_offspring(genomes[i].lineage_id, None, tick).unwrap();
                let _child = reproduce_asexual(&schema, &genomes[i], child_l, MutationPolicy::default(),
                    ReproductionKey { world_seed: seed, birth_ordinal: tick * 100 + i as u64 }).unwrap();
            }
        }
        hyp.step_tick().unwrap();
    }
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let tel = capture_simulation_telemetry(&hyp, &cortex, &mem, &bio, 1, (elapsed_ms * 1000.0 / ticks as f64) as u64,
        (agents as u64 * ticks) as f64 / (elapsed_ms / 1000.0), (agents as u64 * ticks) as f64 / (elapsed_ms / 1000.0));
    if neural_enabled {
        let obs = inspect_agent(&cortex, tmpl, handles[0], ticks, 16, Some(&mem), Some(&genomes[0])).unwrap();
        println!("DEMIURGE-like Observatory sample: agent={} dL1={:.4} mem_records={}",
            obs.stable_agent_id, obs.weight_delta_l1, obs.memory_total_records);
        println!("{}", export_telemetry_json(&tel, "demiurge_like_civilization", seed, "feat/v0.5.0-noosphere"));
    }
    (total_energy_gained, tel.state_hash, elapsed_ms)
}

fn main() {
    let (e_base, h_base, ms_base) = run_cohort(false, 777, 80);
    let (e_neural, h_neural, ms_neural) = run_cohort(true, 777, 80);
    let (_, h_neural_2, _) = run_cohort(true, 777, 80);
    assert_eq!(h_neural, h_neural_2, "neural civilization run must be deterministic");
    println!("Baseline patrol: energy_gained={e_base} hash={h_base:016x} time={ms_base:.2}ms");
    println!("Neural adaptive: energy_gained={e_neural} hash={h_neural:016x} time={ms_neural:.2}ms");
}
