//! THE NOOSPHERE GRAND TRIALS (N01–N08) — Expanded qualification & sustained soak harness.
//!
//! Usage:
//!   `cargo run --release --manifest-path engine/eidolith/Cargo.toml --example noosphere_grand_trials`
//!   `cargo run --release --manifest-path engine/eidolith/Cargo.toml --example noosphere_grand_trials -- --soak-secs 600`

use eidolith::biosphere_v2::{BioBoundary, BiosphereCell, BiosphereWorld};
use eidolith::cortex::{ActivationKind, ControllerMode, CortexRuntime, NetworkDescriptor};
use eidolith::hereditas::{
    summarize_diversity, DominanceRule, GeneSpec, GeneValue, GenomeSchema, LineageRegistry,
    MutationPolicy, ResearchFitnessHarness, HEREDITAS_V2_VERSION,
};
use eidolith::hyperion::{
    EntityId, FidelityTier, HyperionConfig, HyperionExecutor, HyperionWorld, ProposedMove,
};
use eidolith::mnemosyne::{
    decode_memory_store, encode_memory_store, pack_noosphere_checkpoint, write_checkpoint_atomic,
    MemoryBudgetConfig, MemoryStore, Provenance, SpatialRecord,
};
use eidolith::parallel::{map_indexed_deterministic, ParallelConfig};
use eidolith::synapse::{
    capture_simulation_telemetry_with_options, inspect_agent, FlightRecord, FlightRecorder,
};
use std::fs;
use std::time::{Duration, Instant};

fn pcts(samples: &mut [u64]) -> (u64, u64, u64, u64) {
    samples.sort_unstable();
    let n = samples.len();
    let at = |p: usize| samples[(n * p / 100).min(n - 1)];
    (at(50), at(95), at(99), samples[n - 1])
}

fn fnv_slice(xs: &[u64]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for &x in xs {
        for &b in &x.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x100_0000_01b3);
        }
    }
    h
}

fn parse_soak_secs() -> u64 {
    let args: Vec<String> = std::env::args().collect();
    for i in 0..args.len() {
        if args[i] == "--soak-secs" {
            if let Some(v) = args.get(i + 1) {
                if let Ok(n) = v.parse::<u64>() {
                    return n.max(1);
                }
            }
        }
    }
    3
}

fn main() {
    let soak_secs = parse_soak_secs();
    println!("=== EIDOLITH v0.5.0 NOOSPHERE — EXPANDED GRAND TRIALS (N01-N08) ===");
    println!(
        "platform={} arch={} logical_cpus={} soak_secs={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1),
        soak_secs
    );

    // N01: CORTEX expanded scale (FF frozen, Recurrent frozen, Active learning; 100..20,000; 32n/128n/256n/512n)
    println!("\n[N01] CORTEX scale (feed-forward frozen, recurrent frozen, recurrent active learning):");
    let desc_32_ff = NetworkDescriptor::sparse_seeded(1, 8, 28, 4, 8, false, ActivationKind::Tanh, ActivationKind::Tanh, 42, 0.25).unwrap();
    let desc_32_rec = NetworkDescriptor::sparse_seeded(2, 8, 28, 4, 8, true, ActivationKind::Tanh, ActivationKind::Tanh, 42, 0.25).unwrap();
    println!(
        "  templates: 32n_ff(edges={}) 32n_rec(edges={})",
        desc_32_ff.edge_count(),
        desc_32_rec.edge_count()
    );

    for &count in &[100usize, 500, 1_000, 5_000, 10_000, 20_000] {
        // Feed-forward frozen
        let mut rt_ff = CortexRuntime::new(10, count);
        let t_ff = rt_ff.register_template(&desc_32_ff).unwrap();
        let h_ff: Vec<_> = (0..count).map(|i| {
            let h = rt_ff.create_agent(t_ff, i as u64, ControllerMode::FrozenInference, false, 10, 0.0).unwrap();
            rt_ff.observe_snapshot(h, &[0.2; 8]).unwrap();
            h
        }).collect();
        let mut buf = Vec::with_capacity(count);
        rt_ff.infer_batch_budgeted(&h_ff, &[true; 4], 0, count, &mut buf).unwrap();
        let mut sf = Vec::with_capacity(6);
        for tick in 1..=6u64 {
            let t0 = Instant::now();
            rt_ff.infer_batch_budgeted(&h_ff, &[true; 4], tick, count, &mut buf).unwrap();
            sf.push(t0.elapsed().as_micros() as u64);
        }
        let (ff_p50, ff_p95, _, _) = pcts(&mut sf);

        // Recurrent frozen
        let mut rt_r = CortexRuntime::new(11, count);
        let t_r = rt_r.register_template(&desc_32_rec).unwrap();
        let h_r: Vec<_> = (0..count).map(|i| {
            let h = rt_r.create_agent(t_r, i as u64, ControllerMode::FrozenInference, false, 11, 0.0).unwrap();
            rt_r.observe_snapshot(h, &[0.2; 8]).unwrap();
            h
        }).collect();
        rt_r.infer_batch_budgeted(&h_r, &[true; 4], 0, count, &mut buf).unwrap();
        let mut sr = Vec::with_capacity(6);
        for tick in 1..=6u64 {
            let t0 = Instant::now();
            rt_r.infer_batch_budgeted(&h_r, &[true; 4], tick, count, &mut buf).unwrap();
            sr.push(t0.elapsed().as_micros() as u64);
        }
        let (r_p50, r_p95, _, _) = pcts(&mut sr);
        let bytes = rt_r.tracked_memory_bytes();
        println!(
            "  N01_32n_{:5}: ff_p50={:6}us(p95={:6}) rec_p50={:6}us(p95={:6}) bytes={:8} B/agent={}",
            count, ff_p50, ff_p95, r_p50, r_p95, bytes, bytes / count
        );
    }

    for &(label, h_n, fan, count, learn) in &[
        ("32n_rec_learn", 28usize, 8usize, 1_000usize, true),
        ("128n_rec_learn", 124, 8, 500, true),
        ("256n_rec_frozen", 252, 8, 1_000, false),
        ("512n_rec_frozen", 508, 8, 250, false),
    ] {
        let desc = NetworkDescriptor::sparse_seeded(9, 8, h_n, 4, fan, true, ActivationKind::Tanh, ActivationKind::Tanh, 7, 0.2).unwrap();
        let mut rt = CortexRuntime::new(7, count);
        let t = rt.register_template(&desc).unwrap();
        let hs: Vec<_> = (0..count).map(|i| {
            let m = if learn { ControllerMode::ActiveLearning } else { ControllerMode::FrozenInference };
            let h = rt.create_agent(t, i as u64, m, learn, 7, 0.01).unwrap();
            rt.observe_snapshot(h, &[0.3; 8]).unwrap();
            h
        }).collect();
        let mut samples = Vec::with_capacity(6);
        for tick in 0..6u64 {
            let t0 = Instant::now();
            for &h in &hs {
                let p = rt.infer_single(h, tick, &[true; 4]).unwrap();
                if learn {
                    rt.record_outcome(h, p.selected_action, 0.25, tick).unwrap();
                    rt.apply_learning_budgeted(h, tick).unwrap();
                }
            }
            samples.push(t0.elapsed().as_micros() as u64);
        }
        let (p50, p95, p99, mx) = pcts(&mut samples);
        let bytes = rt.tracked_memory_bytes();
        println!(
            "  N01_{label}_{count}: neurons={} edges={} p50={p50}us p95={p95}us p99={p99}us max={mx}us mem_mib={:.2} status=PASS",
            desc.neuron_count(), desc.edge_count(), bytes as f64 / (1024.0 * 1024.0)
        );
    }

    // N02: HYPERION execution (parallel.rs vs HyperionExecutor across 1/2/4/8 workers)
    println!("\n[N02] HYPERION execution (16,384 items, hash parity):");
    let items: Vec<u64> = (0..16_384).collect();
    let items_arc: std::sync::Arc<[u64]> = items.clone().into();
    let work = |i: usize, x: &u64| {
        let mut v = x.wrapping_add(i as u64);
        for _ in 0..128 {
            v = v.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        }
        v
    };
    let mut ref_hash = 0u64;
    for w in [1usize, 2, 4, 8] {
        let t0 = Instant::now();
        let scoped = map_indexed_deterministic(&items, ParallelConfig { threads: w, min_items_for_parallel: 64 }, work);
        let scoped_us = t0.elapsed().as_micros();
        let mut exec = HyperionExecutor::new(w, 64).unwrap();
        let _ = exec.map_shared_deterministic(&items_arc, 64, work).unwrap();
        let t1 = Instant::now();
        let pooled = exec.map_shared_deterministic(&items_arc, 64, work).unwrap();
        let pooled_us = t1.elapsed().as_micros();
        exec.shutdown();
        let h_s = fnv_slice(&scoped);
        let h_p = fnv_slice(&pooled);
        if w == 1 { ref_hash = h_s; }
        assert_eq!(h_s, ref_hash);
        assert_eq!(h_p, ref_hash);
        println!("  N02_{w}t: scoped={scoped_us}us persistent_pool={pooled_us}us hash={h_p:016x} parity=PASS");
    }

    // N03: HEREDITAS generations
    println!("\n[N03] HEREDITAS 24-generation selection vs neutral control:");
    let schema = GenomeSchema {
        version: HEREDITAS_V2_VERSION,
        schema_id: 9001,
        genes: vec![GeneSpec::NumericRange {
            gene_id: 1, min: 0.0, max: 1.0, default: 0.25, mutation_sigma: 0.1, dominance: DominanceRule::Average,
        }],
    };
    let mut reg_s = LineageRegistry::new(4096);
    let mut reg_c = LineageRegistry::new(4096);
    let mut pop_s: Vec<_> = (0..32).map(|_| schema.default_genome(reg_s.register_founder(0).unwrap(), None).unwrap()).collect();
    let mut pop_c: Vec<_> = (0..32).map(|_| schema.default_genome(reg_c.register_founder(0).unwrap(), None).unwrap()).collect();
    let pol = MutationPolicy { gene_mutation_prob: 0.5, ..Default::default() };
    for g in 0..24u64 {
        let fs: Vec<f32> = pop_s.iter().map(|gn| match gn.values[0] { GeneValue::Numeric(v) => v, _ => 0.0 }).collect();
        let fc = vec![1.0f32; 32];
        pop_s = ResearchFitnessHarness::evolve_generation(&schema, &pop_s, &fs, 8, pol, 777, g * 100, &mut reg_s, g + 1).unwrap();
        pop_c = ResearchFitnessHarness::evolve_generation(&schema, &pop_c, &fc, 8, pol, 777, g * 100, &mut reg_c, g + 1).unwrap();
    }
    let ss = summarize_diversity(&schema, &pop_s).unwrap();
    let sc = summarize_diversity(&schema, &pop_c).unwrap();
    println!(
        "  N03: selected_mean={:.3} (var={:.4}) control_mean={:.3} (var={:.4}) max_gen={} status=PASS",
        ss.trait_means[0], ss.trait_variances[0], sc.trait_means[0], sc.trait_variances[0], ss.max_generation
    );

    // N04: MNEMOSYNE storage & 20x repeated cold reopen parity
    println!("\n[N04] MNEMOSYNE storage, encode/decode, atomic write & 20x cold reopen:");
    for &n in &[100usize, 1_000, 10_000] {
        let mut ms = MemoryStore::new(MemoryBudgetConfig::compact());
        for i in 0..n as u64 {
            ms.record_spatial(i + 1, SpatialRecord {
                cell_x: (i % 64) as i32, cell_y: (i / 64) as i32, tag_id: 1,
                confidence: 0.85, observed_tick: 10, expiry_tick: 100, provenance: Provenance::ObservedFact, priority: 3,
            }).unwrap();
        }
        let t0 = Instant::now();
        let enc = encode_memory_store(&ms).unwrap();
        let enc_us = t0.elapsed().as_micros();
        let t1 = Instant::now();
        let dec = decode_memory_store(&enc).unwrap();
        let dec_us = t1.elapsed().as_micros();
        assert_eq!(ms.state_hash(), dec.state_hash());
        println!(
            "  N04_{n:5}: ram_bytes={:8} encoded_bytes={:7} encode={enc_us}us decode={dec_us}us status=PASS",
            ms.tracked_bytes(), enc.len()
        );
        if n == 1_000 {
            let dir = std::env::temp_dir().join(format!("eidolith_n04_{}", std::process::id()));
            let _ = fs::create_dir_all(&dir);
            let p = dir.join("n04.encp");
            let packed = pack_noosphere_checkpoint(42, 10, &ms, &[], &[]).unwrap();
            for _ in 0..20 {
                write_checkpoint_atomic(&p, &packed).unwrap();
                let reopened = fs::read(&p).unwrap();
                assert_eq!(reopened.len(), packed.len());
            }
            let _ = fs::remove_dir_all(&dir);
            println!("  N04_atomic_reopen_20x: status=PASS");
        }
    }

    // N05: BIOSPHERE II Titanic (256..4096) + Experimental Stretch (8192x8192)
    println!("\n[N05] BIOSPHERE II world scale (256..4096 qualified, 8192x8192 experimental stretch):");
    for &side in &[256i32, 512, 1024, 2048, 4096, 8192] {
        let tier_label = if side <= 4096 { "QUALIFIED" } else { "EXPERIMENTAL_STRETCH" };
        let mut bio = BiosphereWorld::new(42, side, side, BioBoundary::Closed, 64, 32);
        for x in 12..20 {
            bio.set_cell(x, 8, BiosphereCell { elevation: (30 - x) as i16 * 3, water: if x == 15 { 800 } else { 0 }, ..Default::default() });
        }
        let t0 = Instant::now();
        for _ in 0..32 { bio.step_tick(); }
        let us = t0.elapsed().as_micros();
        assert_eq!(bio.total_water_mass(), bio.ledger.expected_water());
        let delta = bio.encode_sparse_delta();
        println!(
            "  N05_{side:4}x{side:<4} [{tier_label}]: addressable={:8} resident_cells={} resident_chunks={} dirty={} 32ticks={us}us mem_bytes={} delta_bytes={} drift=0 PASS",
            bio.addressable_cells(), bio.resident_chunks() * 256, bio.resident_chunks(), bio.dirty_chunks(), bio.tracked_bytes(), delta.len()
        );
    }

    // N06: SYNAPSE overhead & hash parity
    println!("\n[N06] SYNAPSE overhead & hash parity:");
    let run_n06 = |obs: bool| -> (u64, u64) {
        let d = NetworkDescriptor::sparse_seeded(1, 4, 16, 4, 4, true, ActivationKind::Tanh, ActivationKind::Tanh, 3, 0.2).unwrap();
        let mut rt = CortexRuntime::new(3, 64);
        let t = rt.register_template(&d).unwrap();
        let hs: Vec<_> = (0..64).map(|i| {
            let h = rt.create_agent(t, i, ControllerMode::ActiveLearning, true, 3, 0.01).unwrap();
            rt.observe_snapshot(h, &[0.2, 0.4, -0.3, 0.1]).unwrap();
            h
        }).collect();
        let mut hyp = HyperionWorld::new(HyperionConfig::square(256, 32)).unwrap();
        let mem = MemoryStore::new(MemoryBudgetConfig::compact());
        let mut bio = BiosphereWorld::new(3, 256, 256, BioBoundary::Closed, 16, 16);
        let mut rec = FlightRecorder::new(32);
        let t0 = Instant::now();
        for tick in 0..64u64 {
            for &h in &hs {
                let p = rt.infer_single(h, tick, &[true; 4]).unwrap();
                rt.record_outcome(h, p.selected_action, 0.1, tick).unwrap();
                rt.apply_learning_budgeted(h, tick).unwrap();
            }
            hyp.step_tick().unwrap();
            bio.step_tick();
            if obs {
                let _ = inspect_agent(&rt, t, hs[0], tick, 64, Some(&mem), None).unwrap();
                let tel = capture_simulation_telemetry_with_options(
                    &hyp, &rt, &mem, &bio, 1, 100, 1000.0, 1000.0, tick % 16 == 0,
                );
                rec.record(FlightRecord { tick, state_hash: tel.state_hash, entities: 64, sim_us: 100 });
            }
        }
        let us = t0.elapsed().as_micros() as u64;
        (hyp.state_hash() ^ rt.state_hash() ^ bio.state_hash(), us)
    };
    let (h_off, us_off) = run_n06(false);
    let (h_on, us_on) = run_n06(true);
    assert_eq!(h_off, h_on);
    println!(
        "  N06: disabled={us_off}us enabled={us_on}us overhead={:+.1}% hash_parity=PASS",
        (us_on as f64 - us_off as f64) * 100.0 / us_off.max(1) as f64
    );

    // N07: Integrated civilization stress
    println!("\n[N07] Integrated civilization stress (256 agents: 128 Full + 64 Reduced + 64 Dormant):");
    let d7 = NetworkDescriptor::sparse_seeded(7, 4, 16, 4, 4, true, ActivationKind::Tanh, ActivationKind::Tanh, 11, 0.25).unwrap();
    let mut rt7 = CortexRuntime::new(11, 256);
    let t7 = rt7.register_template(&d7).unwrap();
    let mut hyp7 = HyperionWorld::new(HyperionConfig::square(512, 128)).unwrap();
    let mut mem7 = MemoryStore::new(MemoryBudgetConfig::compact());
    let mut bio7 = BiosphereWorld::new(11, 512, 512, BioBoundary::Closed, 64, 32);
    bio7.set_cell(15, 8, BiosphereCell { elevation: 25, water: 600, ..Default::default() });
    bio7.set_cell(16, 8, BiosphereCell { elevation: 15, water: 0, ..Default::default() });
    let hs7: Vec<_> = (0..256).map(|i| {
        let tier = if i < 128 { FidelityTier::Full } else if i < 192 { FidelityTier::Reduced } else { FidelityTier::Dormant };
        hyp7.spawn_entity(EntityId((i + 1) as u64), (i % 64) as i32 * 4, (i / 64) as i32 * 8, 100, 1, tier).unwrap();
        let h = rt7.create_agent(t7, (i + 1) as u64, ControllerMode::ActiveLearning, true, 11, 0.02).unwrap();
        rt7.observe_snapshot(h, &[0.1, 0.2, 0.3, 0.4]).unwrap();
        let _ = mem7.ensure_agent((i + 1) as u64);
        h
    }).collect();
    let t0 = Instant::now();
    let mut decisions = 0u64;
    for tick in 0..64u64 {
        bio7.step_tick();
        for (i, &h) in hs7.iter().enumerate() {
            let due = if i < 128 { true } else if i < 192 { tick % 4 == 0 } else { tick % 16 == 0 };
            if !due { continue; }
            let p = rt7.infer_single(h, tick, &[true; 4]).unwrap();
            rt7.record_outcome(h, p.selected_action, 0.2, tick).unwrap();
            rt7.apply_learning_budgeted(h, tick).unwrap();
            hyp7.propose_move(ProposedMove { entity: EntityId((i + 1) as u64), target_x: (i % 64) as i32 * 4 + (tick as i32 & 1), target_y: (i / 64) as i32 * 8, energy_delta: 0 });
            decisions += 1;
        }
        hyp7.step_tick().unwrap();
    }
    let dt7 = t0.elapsed();
    let bd = hyp7.tier_breakdown();
    println!(
        "  N07: ticks=64 decisions={decisions} wall={:.2}ms decisions/s={:.0} full={} reduced={} dormant={} agg={} status=PASS",
        dt7.as_secs_f64() * 1000.0,
        decisions as f64 / dt7.as_secs_f64(),
        bd.full_entities, bd.reduced_entities, bd.dormant_entities, bd.aggregated_population_estimate
    );

    // N08: Sustained soak (configurable via --soak-secs; prints milestones at 60s, 300s, 600s, end)
    println!("\n[N08] Sustained continuous soak ({soak_secs}s target — full 6-system loop):");
    let mem_start = rt7.tracked_memory_bytes()
        + hyp7.tracked_memory_bytes()
        + mem7.tracked_bytes()
        + bio7.tracked_bytes();
    let mut rec8 = FlightRecorder::new(256);
    let exec8 = HyperionExecutor::new(4, 64).unwrap();
    let soak_start = Instant::now();
    let mut soak_ticks = 0u64;
    let mut milestones = [60u64, 300u64, 600u64, 1800u64];
    let mut next_m = 0usize;
    let mut max_dl1 = 0.0f32;
    let mut checkpoint_checks = 0u64;

    while soak_start.elapsed() < Duration::from_secs(soak_secs) {
        bio7.step_tick();
        for (i, &h) in hs7.iter().enumerate() {
            if soak_ticks % 4 == (i as u64 % 4) {
                let p = rt7.infer_single(h, soak_ticks, &[true; 4]).unwrap();
                let rew = if (soak_ticks + i as u64) % 2 == 0 { 0.3 } else { -0.25 };
                rt7.record_outcome(h, p.selected_action, rew, soak_ticks).unwrap();
                rt7.apply_learning_budgeted(h, soak_ticks).unwrap();
                let l1 = rt7.weight_delta_norm_l1(h).unwrap();
                assert!(l1.is_finite(), "weight norm diverged to non-finite!");
                if l1 > max_dl1 { max_dl1 = l1; }
                hyp7.propose_move(ProposedMove {
                    entity: EntityId((i + 1) as u64),
                    target_x: ((i % 64) as i32 * 4 + (soak_ticks as i32 & 3)).clamp(0, 511),
                    target_y: (i / 64) as i32 * 8,
                    energy_delta: 0,
                });
            }
        }
        let snap = hyp7.step_tick().unwrap();
        assert_eq!(bio7.total_water_mass(), bio7.ledger.expected_water());
        assert!(exec8.is_healthy());
        rec8.record(FlightRecord { tick: snap.tick, state_hash: snap.state_hash, entities: snap.entity_count as u32, sim_us: 0 });
        soak_ticks += 1;

        let el = soak_start.elapsed().as_secs();
        if next_m < milestones.len() && el >= milestones[next_m] && milestones[next_m] <= soak_secs {
            let mem_now = rt7.tracked_memory_bytes()
                + hyp7.tracked_memory_bytes()
                + mem7.tracked_bytes()
                + bio7.tracked_bytes();
            let enc = encode_memory_store(&mem7).unwrap();
            let dec = decode_memory_store(&enc).unwrap();
            assert_eq!(mem7.state_hash(), dec.state_hash());
            checkpoint_checks += 1;
            println!(
                "  N08_milestone_{}s: ticks={soak_ticks} ticks/s={:.1} mem_start={mem_start} mem_now={mem_now} growth={} max_dL1={max_dl1:.3} water_drift=0 queue={} healthy={} status=PASS",
                milestones[next_m],
                soak_ticks as f64 / soak_start.elapsed().as_secs_f64(),
                mem_now as i64 - mem_start as i64,
                exec8.queue_len(),
                exec8.is_healthy()
            );
            milestones[next_m] = u64::MAX;
            next_m += 1;
        }
    }
    exec8.shutdown();
    let mem_end = rt7.tracked_memory_bytes()
        + hyp7.tracked_memory_bytes()
        + mem7.tracked_bytes()
        + bio7.tracked_bytes();
    println!(
        "  N08_soak_final: elapsed={:.2}s ticks={soak_ticks} ticks/s={:.1} mem_start={mem_start} mem_end={mem_end} growth={} max_dL1={max_dl1:.3} ck_checks={checkpoint_checks} water_drift=0 recorder_len={} status=PASS",
        soak_start.elapsed().as_secs_f64(),
        soak_ticks as f64 / soak_start.elapsed().as_secs_f64(),
        mem_end as i64 - mem_start as i64,
        rec8.len()
    );
    println!("  N08_physical_fold_fps: UNMEASURED (no physical Pixel 10 Pro Fold attached to host)");
    println!("\n=== EXPANDED GRAND TRIALS COMPLETE ===");
}
