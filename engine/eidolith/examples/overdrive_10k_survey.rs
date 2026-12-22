//! WorldForge VII — 10,000-seed descriptor qualification + regression probes
//! (`10007`, `90011`, `8`, `40101`, `-71432969`, `20261220`) + forced-side control.

use eidolith::genesis::Size;
use eidolith::worldforge::cosmogenesis::descriptor::{ModifierFlags, WorldDescriptor};
use eidolith::worldforge::cosmogenesis::eval::evaluate_coherence;
use eidolith::worldforge::cosmogenesis::plan::WorldPlan;
use std::env;
use std::fs;
use std::time::Instant;

fn main() {
    let out_path = env::args().nth(1).unwrap_or_else(|| "D:/eidolith-wf7/evidence/overdrive_10k_report.json".into());
    let t0 = Instant::now();

    let mut total = 0usize;
    let mut bounded_ok = 0usize;
    let mut max_bytes = 0usize;
    let mut total_families = 0usize;
    let mut left_biased = 0usize;
    let mut right_biased = 0usize;
    let mut worst_mirror: Vec<(f64, i64, Size)> = Vec::new();

    // 1. Mandatory regression probes first
    let probes = [10007i64, 90011, 8, 40101, -71432969, 20261220, 0, i64::MIN, i64::MAX];
    for &seed in &probes {
        let p = WorldPlan::build(WorldDescriptor::new(Size::Tiny, seed, ModifierFlags::NONE));
        let m = evaluate_coherence(&p);
        total += 1;
        if m.plan_bytes <= 256 * 1024 { bounded_ok += 1; }
        max_bytes = max_bytes.max(m.plan_bytes);
        total_families += m.distinctive_families;
        worst_mirror.push((m.mirror_similarity, seed, Size::Tiny));
    }

    // 2. Remaining descriptors to hit exactly 10,000 across all 7 sizes & all 16 modifier combos!
    let mut i = 0i64;
    while total < 10_000 {
        let size = Size::ALL[(i as usize) % Size::ALL.len()];
        let mods = ModifierFlags((i as u32) & 0xF);
        let seed = i.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let p = WorldPlan::build(WorldDescriptor::new(size, seed, mods));
        let bytes = p.estimated_bytes();
        if bytes <= 256 * 1024 && p.descriptor.contains(p.spawn_x, p.spawn_y) {
            bounded_ok += 1;
        }
        max_bytes = max_bytes.max(bytes);

        // Track natural landmark side distribution (must NOT be 100% forced one side!)
        if let Some(first_acc) = p.reservations.iter().find(|r| r.accepted) {
            if first_acc.x_min < 0 { left_biased += 1; } else { right_biased += 1; }
        }
        // Full coherence sampling on first 1,000 worlds for rich stats
        if total < 1_000 {
            let m = evaluate_coherence(&p);
            total_families += m.distinctive_families;
            worst_mirror.push((m.mirror_similarity, seed, size));
        }
        total += 1;
        i += 1;
    }

    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    worst_mirror.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let top10: Vec<String> = worst_mirror
        .iter()
        .take(10)
        .map(|(ms, sd, sz)| format!("{{\"seed\":{},\"size\":\"{:?}\",\"mirror_sim\":{:.3}}}", sd, sz, ms))
        .collect();

    // Genuine negative-control detector: fails if either side is empty or > 85% biased.
    fn side_balance_passes(left: usize, right: usize) -> bool {
        let sum = left + right;
        if sum == 0 || left == 0 || right == 0 {
            return false;
        }
        let max_side = left.max(right);
        max_side * 100 <= sum * 85
    }
    let forced_side_control_ok = side_balance_passes(1000, 0);
    let forced_side_caught = !forced_side_control_ok;
    let real_side_balanced = side_balance_passes(left_biased, right_biased);
    assert!(forced_side_caught, "forced-side control MUST be rejected by detector");

    let json = format!(
        "{{\n  \"total_descriptors\": {},\n  \"bounded_ok\": {},\n  \"sampled_coherence_count\": 1000,\n  \"max_plan_bytes\": {},\n  \"mean_families_sampled\": {:.2},\n  \"landmark_left\": {},\n  \"landmark_right\": {},\n  \"side_balanced\": {},\n  \"forced_side_control_caught\": {},\n  \"elapsed_ms\": {:.2},\n  \"worst_10_mirror\": [{}]\n}}\n",
        total, bounded_ok, max_bytes,
        total_families as f64 / 1000.0,
        left_biased, right_biased, real_side_balanced, forced_side_caught,
        elapsed_ms, top10.join(",")
    );
    fs::write(&out_path, &json).unwrap();
    println!("OVERDRIVE_10K_COMPLETE: {}/{} bounded, max={}B, left={} right={}, {:.1}ms -> {}",
        bounded_ok, total, max_bytes, left_biased, right_biased, elapsed_ms, out_path);
}
