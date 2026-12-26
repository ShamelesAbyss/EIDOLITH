# HEREDITAS — Genetics, Reproduction, and Neuroevolution

Module: `engine/eidolith/src/hereditas.rs` (preserves all v1 `recombine_v1` APIs and tests intact).

## Capabilities
- **v1 (preserved)**: `recombine_v1`, `TraitRule`, `ProbabilityQ16`, `ReproductionKey`, `Offspring` (up to `MAX_LOCI = 64`).
- **v2 (additive)**:
  - `GenomeSchema` (versioned, deterministic FNV-1a `schema_hash`, up to `MAX_GENES = 128`) with `GeneSpec::NumericRange` (`DominanceRule::{Average, DominantA, DominantB, RandomAllele, Max, Min}`) and `GeneSpec::Categorical`.
  - `NeuralGenomeDescriptor`: encodes bounded CORTEX initialization/learning hyperparameters (`hidden_count`, `avg_fan_in`, `recurrent`, `learning_rate`, `trace_decay`, `reward_sensitivity`, `exploration_rate`, `weight_seed`) without cyclic dependencies.
  - `express_phenotype`: deterministic genotype -> phenotype mapping separated from learned CORTEX weights and MNEMOSYNE memory.
  - `reproduce_asexual` and `reproduce_sexual` (`CrossoverMode::{Uniform, SinglePoint, TwoPoint}`) with independent deterministic streams and full post-mutation validation.
  - `LineageRegistry` (capped at `MAX_LINEAGE_RECORDS = 65,536`) tracking parent links, generations, and birth ticks.
  - `summarize_diversity`: trait means, variances, mins, maxs, unique lineages, max generation, and sampled kinship.
  - `ResearchFitnessHarness`: clearly separated research-mode selection harness (elitism + uniform crossover) distinct from ecological natural selection.
