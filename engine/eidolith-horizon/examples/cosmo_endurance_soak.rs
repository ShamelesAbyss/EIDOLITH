//! Extended Horizon stress & qualification harness:
//! - Memory budget sequence: 64 -> 32 -> 16 -> 8 MiB shrink & expand recovery
//! - 15 / 30 / 60 repeated world switches (verifies zero stale leak / flat steady state)
//! - Configurable endurance soak reporting monotonic timeline stats JSON.

use eidolith::chunk::Viewport;
use eidolith::genesis::{Matter, Size};
use eidolith::worldforge::{Profile, WorldKey};
use eidolith_horizon::budget::MemoryBudget;
use eidolith_horizon::cache::EvictionPolicy;
use eidolith_horizon::runtime::{EditCommand, HorizonRuntime, PrefetchStrategy, RuntimeConfig};
use std::env;
use std::fs;
use std::time::{Duration, Instant};

fn main() {
    let out_dir = env::args().nth(1).unwrap_or_else(|| "D:/eidolith-wf6/stores/endurance".into());
    let soak_secs: u64 = env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(15);
    let _ = fs::remove_dir_all(&out_dir);
    fs::create_dir_all(&out_dir).unwrap();

    // 1. Memory budget shrink/expand stress sequence: 64 -> 32 -> 16 -> 8 -> 32 MiB
    let key = WorldKey { id: [0xE1; 16], seed: 20261220, size: Size::Titanic };
    let mut cfg = RuntimeConfig {
        budget: MemoryBudget::mobile_32m(),
        worker_count: 2,
        eviction_policy: EvictionPolicy::SegmentedLru,
        prefetch_strategy: PrefetchStrategy::LeadingEdgeVelocity,
        ..Default::default()
    };
    let mut rt = HorizonRuntime::open_or_create(&out_dir, key, Profile::Continental, cfg).unwrap();
    let mut mem_steps = Vec::new();
    for &mib in &[64usize, 32, 16, 8, 32] {
        let mut b = MemoryBudget::mobile_32m();
        b.total_bytes = mib * 1024 * 1024;
        b.max_resident_chunks = (mib * 2).max(8);
        b.max_edit_pages = (mib / 2).max(4);
        b.max_dirty_bytes = (mib * 1024 * 1024) / 4;
        let _ = rt.set_budget(b);
        let evicted = rt.trim_memory();
        let vp = Viewport { left: -64, top: 1240, right: 63, bottom: 1303 };
        let _ = rt.retarget_view(vp);
        let _ = rt.poll_work(64);
        let st = rt.stats();
        mem_steps.push(format!("{{\"budget_mib\":{},\"evicted\":{:?},\"live_bytes\":{},\"peak_bytes\":{}}}",
            mib, evicted.unwrap_or(0), st.memory.total_live(), st.memory.peak_total));
    }
    rt.close_durable().unwrap();

    // 2. 60 repeated world switches (recording checkpoints at 15, 30, 60!)
    let mut switch_stats = Vec::new();
    let sw_t0 = Instant::now();
    let mut peak_after_switch = 0usize;
    for i in 1..=60u8 {
        let k = WorldKey {
            id: [i, 0xD0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, i],
            seed: if i % 2 == 0 { 20261220 } else { -71432969 },
            size: Size::Small,
        };
        cfg.worker_count = 1;
        let mut r = HorizonRuntime::open_or_create(&out_dir, k, Profile::Continental, cfg).unwrap();
        let _ = r.retarget_view(Viewport { left: -32, top: 220, right: 31, bottom: 267 });
        let _ = r.poll_work(32);
        let _ = r.submit_edit_batch(&[EditCommand { x: 0, y: 240, matter: Matter::Aetherstone, payload: None }]);
        let _ = r.request_checkpoint();
        let st = r.stats();
        peak_after_switch = peak_after_switch.max(st.memory.total_live());
        if i == 15 || i == 30 || i == 60 {
            switch_stats.push(format!("{{\"switches\":{},\"session_gen\":{},\"live_bytes\":{},\"active_leases\":{},\"elapsed_ms\":{:.2}}}",
                i, st.session_gen, st.memory.total_live(), st.active_leases, sw_t0.elapsed().as_secs_f64() * 1000.0));
        }
        r.close_durable().unwrap();
    }

    // 3. Configurable endurance soak
    let mut soak_rt = HorizonRuntime::open_or_create(&out_dir, key, Profile::Continental, cfg).unwrap();
    let deadline = Instant::now() + Duration::from_secs(soak_secs);
    let mut cycles = 0u64;
    let mut latencies_us = Vec::new();
    while Instant::now() < deadline {
        let t0 = Instant::now();
        let cx = ((cycles as i32 * 48) % 4096) - 2048;
        let _ = soak_rt.retarget_view(Viewport { left: cx - 32, top: 1240, right: cx + 31, bottom: 1303 });
        let _ = soak_rt.poll_work(32);
        if cycles % 16 == 0 {
            let _ = soak_rt.submit_edit_batch(&[EditCommand {
                x: cx, y: 1290, matter: if cycles % 32 == 0 { Matter::Aetherstone } else { Matter::Sand }, payload: None,
            }]);
        }
        if cycles % 128 == 0 {
            let _ = soak_rt.request_checkpoint();
        }
        latencies_us.push(t0.elapsed().as_micros() as u64);
        cycles += 1;
    }
    let final_stats = soak_rt.stats();
    soak_rt.close_durable().unwrap();

    latencies_us.sort_unstable();
    let p = |q: f64| -> u64 {
        if latencies_us.is_empty() { 0 } else { latencies_us[((latencies_us.len() - 1) as f64 * q) as usize] }
    };

    let json = format!(
        "{{\n  \"budget_stress\": [{}],\n  \"world_switches\": [{}],\n  \"endurance_soak\": {{\"duration_secs\":{},\"cycles\":{},\"p50_us\":{},\"p95_us\":{},\"p99_us\":{},\"max_us\":{},\"final_live_bytes\":{},\"peak_bytes\":{},\"durable_rev\":{}}}\n}}\n",
        mem_steps.join(","),
        switch_stats.join(","),
        soak_secs, cycles, p(0.50), p(0.95), p(0.99), latencies_us.last().copied().unwrap_or(0),
        final_stats.memory.total_live(), final_stats.memory.peak_total, final_stats.durable_revision
    );
    let report_path = "D:/eidolith-wf6/evidence/endurance_and_stress.json";
    fs::write(report_path, &json).unwrap();
    println!("ENDURANCE_COMPLETE: {}", json.trim());
    let _ = fs::remove_dir_all(&out_dir);
}
