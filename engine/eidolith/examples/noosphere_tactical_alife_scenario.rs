//! Representative Consumer Scenario 2 (NOEMA / The-Last-Expedition-like):
//! Distinct artificial-life & adaptive tactical squad rules using NOOSPHERE APIs
//! with zero DEMIURGE-specific concepts — proving engine generality.

use eidolith::cortex::{ActivationKind, ControllerMode, CortexRuntime, NetworkDescriptor};
use eidolith::hereditas::{
    express_phenotype, summarize_diversity, DominanceRule, GeneSpec, GenomeSchema, LineageRegistry,
    MutationPolicy, ResearchFitnessHarness, HEREDITAS_V2_VERSION,
};
use eidolith::mnemosyne::{MemoryBudgetConfig, MemoryStore};

fn main() {
    let seed = 2026u64;
    let squad_size = 16usize;
    let generations = 12u64;

    let schema = GenomeSchema {
        version: HEREDITAS_V2_VERSION,
        schema_id: 3001, // Distinct consumer schema: tactical evasion/flank & acoustic sensitivity
        genes: vec![
            GeneSpec::NumericRange {
                gene_id: 1, min: 0.0, max: 1.0, default: 0.3, mutation_sigma: 0.12, dominance: DominanceRule::Average,
            },
            GeneSpec::Categorical {
                gene_id: 2, variant_count: 3, default: 0, mutation_rate: 0.15,
            },
        ],
    };
    let desc = NetworkDescriptor::dense_seeded(
        3001, 4, 8, 3, true, ActivationKind::Tanh, ActivationKind::Tanh, seed, 0.35,
    )
    .unwrap();
    let mut reg = LineageRegistry::new(4096);
    let mut pop: Vec<_> = (0..squad_size)
        .map(|_| schema.default_genome(reg.register_founder(0).unwrap(), None).unwrap())
        .collect();
    let mut mem = MemoryStore::new(MemoryBudgetConfig::compact());

    println!("=== NOEMA/TLE-like Tactical Artificial-Life Evolution ===");
    for gen in 0..generations {
        let mut cortex = CortexRuntime::new(seed + gen, squad_size);
        let tmpl = cortex.register_template(&desc).unwrap();
        let mut fitness = Vec::with_capacity(squad_size);

        for (i, g) in pop.iter().enumerate() {
            let id = (gen * 100 + i as u64) + 1;
            let h = cortex.create_agent(tmpl, id, ControllerMode::ActiveLearning, true, seed, 0.05).unwrap();
            let pheno = express_phenotype(&schema, g, &[0.0]).unwrap();
            let sensitivity = pheno.numeric_traits[0];
            let mut score = 0.0f32;
            for step in 0..16u64 {
                let incoming_threat = if step % 3 == 0 { 1.0 } else { 0.1 };
                let inp = [incoming_threat, sensitivity, (step as f32 * 0.2).sin(), 0.25];
                cortex.observe_snapshot(h, &inp).unwrap();
                let act = cortex.infer_single(h, step, &[true; 3]).unwrap().selected_action;
                // Evade (action 0) under threat succeeds proportional to sensory gene.
                let r = if incoming_threat > 0.5 && act == 0 {
                    0.5 + sensitivity * 0.5
                } else if incoming_threat <= 0.5 && act == 2 {
                    0.4
                } else {
                    -0.2
                };
                cortex.record_outcome(h, act, r, step).unwrap();
                cortex.apply_learning_budgeted(h, step).unwrap();
                let _ = mem.reinforce_association(id, if incoming_threat > 0.5 { 1 } else { 0 }, act as u16, r, step);
                score += r;
            }
            fitness.push(score + sensitivity * 4.0);
        }
        let summary = summarize_diversity(&schema, &pop).unwrap();
        if gen == 0 || gen == generations - 1 {
            println!("gen={:2} pop={} mean_sensitivity={:.3} variance={:.4} max_gen={}",
                gen, summary.population_size, summary.trait_means[0], summary.trait_variances[0], summary.max_generation);
        }
        pop = ResearchFitnessHarness::evolve_generation(
            &schema, &pop, &fitness, 4, MutationPolicy::default(), seed, gen * 50, &mut reg, gen + 1,
        )
        .unwrap();
    }
    println!("NOEMA_TLE_SCENARIO_PASS lineages={} mem_agents={}", reg.len(), mem.agent_count());
}
