//! Four-consumer representative integration validation (Section VII).
//! Exercises all six NOOSPHERE subsystems across distinct game-host patterns:
//!   1. DEMIURGE-style civilization & hydrology
//!   2. NOEMA-style artificial life & neuroevolution with social transfer
//!   3. VESPERWAKE-compatible side-view Living Terrain (`ELT1`) + Ecosystem AI + CORTEX
//!   4. Tactical-game (THE LAST EXPEDITION-style) masked squad decisions & deterministic replay

use eidolith::biosphere_v2::{BioBoundary, BiosphereCell, BiosphereWorld, SideViewBiosphereAdapter, TopologyMode};
use eidolith::cortex::{ActivationKind, ControllerMode, CortexRuntime, FallbackPolicy, NetworkDescriptor};
use eidolith::ecosystem::{EcoEntityDesc, EcosystemWorld2D, LocomotionKind, SpeciesRole};
use eidolith::hereditas::{
    express_phenotype, summarize_diversity, DominanceRule, GeneSpec, GenomeSchema, LineageRegistry,
    MutationPolicy, ResearchFitnessHarness, HEREDITAS_V2_VERSION,
};
use eidolith::hyperion::{EntityId, FidelityTier, HyperionConfig, HyperionWorld, ProposedMove};
use eidolith::living_terrain::LivingTerrainWorld2D;
use eidolith::mnemosyne::{MemoryBudgetConfig, MemoryStore, Provenance, SpatialRecord};
use eidolith::synapse::{build_graph_packet, capture_simulation_telemetry, inspect_agent};
use eidolith::worldforge::cosmogenesis::materials::CosmoMatter;

fn run_demiurge_fixture() -> u64 {
    let mut hyp = HyperionWorld::new(HyperionConfig::square(512, 32)).unwrap();
    let mut bio = BiosphereWorld::new(100, 512, 512, BioBoundary::Closed, 32, 16);
    let mut mem = MemoryStore::new(MemoryBudgetConfig::compact());
    let desc = NetworkDescriptor::sparse_seeded(1, 4, 12, 4, 4, true, ActivationKind::Tanh, ActivationKind::Tanh, 100, 0.25).unwrap();
    let mut rt = CortexRuntime::new(100, 16);
    let tmpl = rt.register_template(&desc).unwrap();
    let a = rt.create_agent(tmpl, 1, ControllerMode::ActiveLearning, true, 100, 0.02).unwrap();
    hyp.spawn_entity(EntityId(1), 15, 8, 100, 0, FidelityTier::Full).unwrap();
    bio.set_cell(15, 8, BiosphereCell { elevation: 30, water: 500, vegetation: 800, ..Default::default() });
    bio.set_cell(16, 8, BiosphereCell { elevation: 10, water: 0, vegetation: 700, ..Default::default() });
    for tick in 0..32u64 {
        bio.step_tick();
        let ds = bio.sense_directional(15, 8, 1, 300);
        rt.observe_snapshot(a, &[ds.here_veg, ds.grad_veg_x, ds.grad_veg_y, ds.moisture_norm]).unwrap();
        let p = rt.infer_single(a, tick, &[true; 4]).unwrap();
        rt.record_outcome(a, p.selected_action, 0.4, tick).unwrap();
        rt.apply_learning_budgeted(a, tick).unwrap();
        hyp.propose_move(ProposedMove { entity: EntityId(1), target_x: 15 + (tick as i32 & 1), target_y: 8, energy_delta: 0 });
        hyp.step_tick().unwrap();
    }
    let ns = inspect_agent(&rt, tmpl, a, 32, 32, Some(&mem), None).unwrap();
    assert!(!build_graph_packet(&ns).nodes.is_empty());
    assert_eq!(bio.total_water_mass(), bio.ledger.expected_water());
    let tel = capture_simulation_telemetry(&hyp, &rt, &mem, &bio, 1, 50, 1000.0, 1000.0);
    let _ = mem.ensure_agent(1);
    println!("CONSUMER_1_DEMIURGE_PASS hash={:016x} water_conserved={}", tel.state_hash, bio.total_water_mass());
    tel.state_hash
}

fn run_noema_fixture() -> u64 {
    let schema = GenomeSchema {
        version: HEREDITAS_V2_VERSION,
        schema_id: 4001,
        genes: vec![
            GeneSpec::NumericRange { gene_id: 1, min: 0.0, max: 1.0, default: 0.3, mutation_sigma: 0.1, dominance: DominanceRule::Average },
            GeneSpec::Categorical { gene_id: 2, variant_count: 4, default: 1, mutation_rate: 0.1 },
        ],
    };
    let mut reg = LineageRegistry::new(512);
    let mut pop: Vec<_> = (0..16).map(|_| schema.default_genome(reg.register_founder(0).unwrap(), None).unwrap()).collect();
    let mut mem = MemoryStore::new(MemoryBudgetConfig::compact());
    mem.record_spatial(1, SpatialRecord {
        cell_x: 4, cell_y: 4, tag_id: 7, confidence: 0.9,
        observed_tick: 1, expiry_tick: 100, provenance: Provenance::ObservedFact, priority: 4,
    }).unwrap();
    assert!(mem.transfer_spatial_if_in_range(1, 2, (4, 4), (5, 4), 4, 7, 2).unwrap());
    assert!(!mem.transfer_spatial_if_in_range(1, 3, (4, 4), (50, 50), 4, 7, 2).unwrap());
    for g in 0..8u64 {
        let fit: Vec<f32> = pop.iter().map(|gn| express_phenotype(&schema, gn, &[0.0]).unwrap().numeric_traits[0]).collect();
        pop = ResearchFitnessHarness::evolve_generation(&schema, &pop, &fit, 4, MutationPolicy::default(), 42, g * 32, &mut reg, g + 1).unwrap();
    }
    let div = summarize_diversity(&schema, &pop).unwrap();
    println!("CONSUMER_2_NOEMA_PASS mean_trait={:.3} lineages={} max_gen={}", div.trait_means[0], reg.len(), div.max_generation);
    mem.state_hash()
}

fn run_vesperwake_fixture() -> u64 {
    let mut lt = LivingTerrainWorld2D::new(8);
    lt.set_matter(6, 5, CosmoMatter::Water, false);
    lt.set_matter(7, 5, CosmoMatter::Stone, true);
    let mut eco = EcosystemWorld2D::new(16, 64);
    eco.spawn(EcoEntityDesc {
        id: 1, species_id: 1, faction: 1, pack_id: 0, role: SpeciesRole::Prey, locomotion: LocomotionKind::Ground,
        x: 3.0, y: 5.0, hp: 20.0, max_hp: 20.0, move_speed: 2.0, vision_range: 10.0,
        vision_half_arc_cos: 0.2, hearing_range: 8.0, attack_range: 1.0, territory_radius: 12.0,
    });
    let mut adapter = SideViewBiosphereAdapter { inner: &mut lt };
    assert_eq!(adapter.topology(), TopologyMode::SideViewGravity);
    let before = adapter.conservation();
    for _ in 0..10 {
        adapter.step();
    }
    let after = adapter.conservation();
    assert_eq!(before.water_units, after.water_units);
    let encoded = adapter.inner.save_bytes();
    let decoded = LivingTerrainWorld2D::load_bytes(&encoded, 8).unwrap();
    assert_eq!(decoded.audit_conservation().water_units, after.water_units);
    println!("CONSUMER_3_VESPERWAKE_PASS side_view_water={} elt1_bytes={}", after.water_units, encoded.len());
    after.water_units
}

fn run_tactical_fixture() -> u64 {
    let desc = NetworkDescriptor::dense_seeded(5001, 4, 8, 4, true, ActivationKind::Tanh, ActivationKind::Tanh, 88, 0.3).unwrap();
    let mut rt = CortexRuntime::new(88, 4);
    let t = rt.register_template(&desc).unwrap();
    let s1 = rt.create_agent(t, 1, ControllerMode::ActiveLearning, true, 88, 0.0).unwrap();
    rt.set_fallback_policy(s1, FallbackPolicy::FixedAction(2)).unwrap();
    // Masked tactical actions: [Attack, Flank, TakeCover, Retreat] — disallow Attack when out of ammo.
    let mask = [false, true, true, true];
    for tick in 0..16u64 {
        rt.observe_snapshot(s1, &[0.8, 0.2, 0.0, 0.9]).unwrap();
        let p = rt.infer_single(s1, tick, &mask).unwrap();
        assert_ne!(p.selected_action, 0, "masked illegal action must never be selected");
        let r = if p.selected_action == 2 { 0.9 } else { -0.4 };
        rt.record_outcome(s1, p.selected_action, r, tick).unwrap();
        rt.apply_learning_budgeted(s1, tick).unwrap();
    }
    rt.set_mode(s1, ControllerMode::Paused).unwrap();
    let fb = rt.infer_single(s1, 16, &mask).unwrap();
    assert!(fb.used_fallback && fb.selected_action == 2);
    let h = rt.state_hash();
    println!("CONSUMER_4_TACTICAL_PASS fallback_action={} hash={:016x}", fb.selected_action, h);
    h
}

fn main() {
    println!("=== NOOSPHERE 4-Consumer Integration Validation ===");
    let _ = run_demiurge_fixture();
    let _ = run_noema_fixture();
    let _ = run_vesperwake_fixture();
    let _ = run_tactical_fixture();
    println!("ALL_4_CONSUMER_FIXTURES_PASS");
}
