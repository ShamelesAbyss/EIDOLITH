//! Seven minimal runnable NOOSPHERE usage examples covering all six engine subsystems.
//! Run: `cargo run --release --manifest-path engine/eidolith/Cargo.toml --example noosphere_quickstart_examples`

use eidolith::biosphere_v2::{BioBoundary, BiosphereCell, BiosphereWorld};
use eidolith::cortex::{ActivationKind, ControllerMode, CortexRuntime, NetworkDescriptor};
use eidolith::hereditas::{
    express_phenotype, reproduce_sexual, CrossoverMode, DominanceRule, GeneSpec, GenomeSchema,
    LineageRegistry, MutationPolicy, ReproductionKey, HEREDITAS_V2_VERSION,
};
use eidolith::hyperion::{ChunkCoord, EntityId, FidelityTier, HyperionConfig, HyperionWorld, ProposedMove};
use eidolith::mnemosyne::{
    decode_memory_store, encode_memory_store, MemoryBudgetConfig, MemoryStore, Provenance, SpatialRecord,
};
use eidolith::synapse::{build_graph_packet, capture_simulation_telemetry, export_telemetry_json, inspect_agent};

fn main() {
    println!("=== NOOSPHERE Quickstart Examples (7/7) ===");

    // 1. Create and step a deterministic neural controller.
    let desc = NetworkDescriptor::dense_seeded(1, 4, 8, 3, true, ActivationKind::Tanh, ActivationKind::Tanh, 42, 0.3)
        .expect("valid descriptor");
    let mut cortex = CortexRuntime::new(42, 64);
    let tmpl = cortex.register_template(&desc).expect("template");
    let a = cortex.create_agent(tmpl, 1, ControllerMode::ActiveLearning, true, 42, 0.0).expect("agent a");
    cortex.observe_snapshot(a, &[0.5, -0.2, 0.8, 0.1]).expect("obs");
    let prop = cortex.infer_single(a, 1, &[true, true, true]).expect("infer");
    println!("1. Single controller: action={} scores={:?}", prop.selected_action, prop.scores);

    // 2. Train two agents with distinct rewards and inspect the difference.
    let b = cortex.create_agent(tmpl, 2, ControllerMode::ActiveLearning, true, 42, 0.0).expect("agent b");
    cortex.observe_snapshot(b, &[0.5, -0.2, 0.8, 0.1]).expect("obs b");
    let pb = cortex.infer_single(b, 1, &[true, true, true]).expect("infer b");
    cortex.record_outcome(a, prop.selected_action, 1.0, 1).expect("outcome a");
    cortex.apply_learning_budgeted(a, 1).expect("learn a");
    cortex.record_outcome(b, pb.selected_action, -1.0, 1).expect("outcome b");
    cortex.apply_learning_budgeted(b, 1).expect("learn b");
    println!(
        "2. Divergent training: dL1_a={:.4} dL1_b={:.4}",
        cortex.weight_delta_norm_l1(a).unwrap(),
        cortex.weight_delta_norm_l1(b).unwrap()
    );

    // 3. Spawn, migrate across chunk boundary, and save/reopen memory.
    let mut hyp = HyperionWorld::new(HyperionConfig::square(256, 32)).expect("hyperion");
    hyp.spawn_entity(EntityId(1), 15, 10, 100, 0, FidelityTier::Full).expect("spawn");
    hyp.propose_move(ProposedMove { entity: EntityId(1), target_x: 16, target_y: 10, energy_delta: -1 });
    let snap = hyp.step_tick().expect("step");
    let mut mem = MemoryStore::new(MemoryBudgetConfig::compact());
    mem.record_spatial(1, SpatialRecord {
        cell_x: 16, cell_y: 10, tag_id: 1, confidence: 0.9,
        observed_tick: 1, expiry_tick: 50, provenance: Provenance::ObservedFact, priority: 5,
    }).expect("mem");
    let encoded = encode_memory_store(&mem).expect("encode");
    let decoded = decode_memory_store(&encoded).expect("decode");
    assert_eq!(mem.state_hash(), decoded.state_hash());
    println!("3. Migrate & save/reopen: migrations={} chunk={:?} mem_bytes={}",
        snap.migrations_last_tick, hyp.entity(EntityId(1)).unwrap().chunk, encoded.len());

    // 4. Recombine genomes and validate offspring.
    let schema = GenomeSchema {
        version: HEREDITAS_V2_VERSION,
        schema_id: 10,
        genes: vec![GeneSpec::NumericRange {
            gene_id: 1, min: 0.0, max: 1.0, default: 0.5, mutation_sigma: 0.1, dominance: DominanceRule::Average,
        }],
    };
    let mut reg = LineageRegistry::new(64);
    let fa = reg.register_founder(0).unwrap();
    let fb = reg.register_founder(0).unwrap();
    let pa = schema.default_genome(fa, None).unwrap();
    let pb_g = schema.default_genome(fb, None).unwrap();
    let child_lid = reg.register_offspring(fa, Some(fb), 1).unwrap();
    let child = reproduce_sexual(&schema, &pa, &pb_g, child_lid, CrossoverMode::Uniform, MutationPolicy::default(),
        ReproductionKey { world_seed: 42, birth_ordinal: 1 }).expect("child");
    let pheno = express_phenotype(&schema, &child, &[0.0]).expect("pheno");
    println!("4. Recombine genome: child_gen={} trait0={:.3}", child.generation, pheno.numeric_traits[0]);

    // 5. Transfer water mass across region boundaries with exact integer conservation.
    let mut bio = BiosphereWorld::new(42, 64, 64, BioBoundary::Closed, 16, 16);
    bio.set_cell(15, 8, BiosphereCell { elevation: 30, water: 600, ..Default::default() });
    bio.set_cell(16, 8, BiosphereCell { elevation: 10, water: 0, ..Default::default() });
    for _ in 0..5 { bio.step_tick(); }
    assert_eq!(bio.total_water_mass(), bio.ledger.expected_water());
    println!("5. Hydrology seam transfer: transfers={} water_conserved={}",
        bio.ledger.cross_chunk_transfers, bio.total_water_mass());

    // 6. Read real diagnostics and build bounded network graph packet.
    let ns = inspect_agent(&cortex, tmpl, a, 1, 32, Some(&mem), Some(&child)).expect("inspect");
    let gp = build_graph_packet(&ns);
    println!("6. SYNAPSE graph packet: nodes={} sampled_edges={}", gp.nodes.len(), gp.edges.len());

    // 7. Compose all six systems into a single telemetry export.
    let tel = capture_simulation_telemetry(&hyp, &cortex, &mem, &bio, 1, 100, 10_000.0, 10_000.0);
    let _ = ChunkCoord::from_cell(16, 10);
    println!("7. Unified JSON:\n{}", export_telemetry_json(&tel, "quickstart", 42, "feat/v0.5.0-noosphere"));
}
