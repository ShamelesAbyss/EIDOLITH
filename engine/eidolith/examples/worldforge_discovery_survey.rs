//! Reproducible WorldForge III discovery & traversal survey with paired V1 vs V2 comparison.
//!
//! Partitions:
//! - Regression corpus: seeds -256..=255 across all 7 sizes (3,584 configs).
//! - Tuning corpus:     seeds 10_000..10_064 (Tiny; disjoint stream).
//! - Locked Eval:       seeds 90_000..90_064 (Tiny; strictly held-out, never tuned against).
//!
//! Usage:
//!   cargo run --release --example worldforge_discovery_survey -- [--corpus regression|tuning|locked|all] [--policy v1|v2|compare]

use std::collections::BTreeMap;

use eidolith::genesis::Size;
use eidolith::worldforge::discovery::{
    fauna_opportunity, find_shortest_route, is_fauna_supported, is_landmark_supported,
    landmark_opportunity, resolve_spawn, run_blind_walk, ContinentalWorldView, DiscoveryOutcome,
    Opportunity, SearchBudget, TraversalProfile, WalkStrategy,
};
use eidolith::worldforge::population::{
    query_with_policy, Movement, PlacementPolicy, Region, REGION_SIDE,
};
use eidolith::worldforge::{Profile, WorldKey};

#[derive(Clone, Debug)]
struct WorldRecord {
    seed: i64,
    size: Size,
    province: String,
    generated: usize,
    supported: usize,
    grounded: usize,
    swimming: usize,
    flying: usize,
    landmarks: usize,
    left_first_action: Option<u32>,
    right_first_action: Option<u32>,
    cue_first_action: Option<u32>,
    shortest_reachable_cost: Option<u32>,
    shortest_outcome: Option<DiscoveryOutcome>,
    left_empty_gap: u32,
    right_empty_gap: u32,
    best_first_action: Option<u32>,
}

fn collect_surface_opportunities(
    view: &ContinentalWorldView,
    spawn: (i32, i32),
    radius_regions: i32,
    key: WorldKey,
    policy: PlacementPolicy,
) -> (usize, usize, usize, usize, usize, usize, Vec<Opportunity>) {
    let center = Region::containing(spawn.0, spawn.1);
    let mut generated = 0usize;
    let mut supported = 0usize;
    let mut grounded = 0usize;
    let mut swimming = 0usize;
    let mut flying = 0usize;
    let mut landmarks = 0usize;
    let mut opps = Vec::new();
    for ry in (center.y - 2).max(0)..=(center.y + 2) {
        for rx in (center.x - radius_regions)..=(center.x + radius_regions) {
            let Some(pop) = query_with_policy(key, Profile::Continental, Region { x: rx, y: ry }, policy) else {
                continue;
            };
            for c in pop.fauna.into_iter().flatten() {
                generated += 1;
                match c.movement {
                    Movement::Grounded => grounded += 1,
                    Movement::Swimming => swimming += 1,
                    Movement::Flying => flying += 1,
                }
                if is_fauna_supported(view, c) {
                    supported += 1;
                    opps.push(fauna_opportunity(c));
                }
            }
            if let Some(lm) = pop.landmark {
                generated += 1;
                landmarks += 1;
                if is_landmark_supported(view, lm) {
                    supported += 1;
                    opps.push(landmark_opportunity(lm));
                }
            }
        }
    }
    (generated, supported, grounded, swimming, flying, landmarks, opps)
}

fn probe_world(seed: i64, size: Size, policy: PlacementPolicy, run_oracle: bool) -> WorldRecord {
    let key = WorldKey { id: [3; 16], seed, size };
    let view = ContinentalWorldView::new(key, 1);
    let profile = TraversalProfile::new_traveler();
    let province = view
        .terrain
        .column(0)
        .map(|c| format!("{:?}", c.province))
        .unwrap_or_else(|| "Unknown".into());
    let Some(spawn) = resolve_spawn(&view, 0, &profile) else {
        return WorldRecord {
            seed,
            size,
            province,
            generated: 0,
            supported: 0,
            grounded: 0,
            swimming: 0,
            flying: 0,
            landmarks: 0,
            left_first_action: None,
            right_first_action: None,
            cue_first_action: None,
            shortest_reachable_cost: None,
            shortest_outcome: run_oracle.then_some(DiscoveryOutcome::MissingInput),
            left_empty_gap: 0,
            right_empty_gap: 0,
            best_first_action: None,
        };
    };

    let (generated, supported, grounded, swimming, flying, landmarks, opps) =
        collect_surface_opportunities(&view, spawn, 3, key, policy);

    let max_steps = 120u32;
    let vision = 14i32;
    let left = run_blind_walk(&view, &profile, &opps, spawn, WalkStrategy::LeftFirst, max_steps, vision);
    let right = run_blind_walk(&view, &profile, &opps, spawn, WalkStrategy::RightFirst, max_steps, vision);
    let cue = run_blind_walk(&view, &profile, &opps, spawn, WalkStrategy::CueFollowing, max_steps, vision);

    let (shortest_outcome, shortest_cost) = if run_oracle {
        let actionable: Vec<&Opportunity> = opps
            .iter()
            .filter(|o| o.kind.is_actionable() && o.required_tool_tier <= profile.tool_tier)
            .collect();
        if actionable.is_empty() {
            let out = if generated == 0 {
                DiscoveryOutcome::NoCandidate
            } else {
                DiscoveryOutcome::NoSupportedCandidate
            };
            (Some(out), None)
        } else {
            let nearest = actionable
                .into_iter()
                .min_by_key(|o| (o.anchor.0 - spawn.0).abs() + (o.anchor.1 - spawn.1).abs())
                .unwrap();
            let budget = SearchBudget {
                max_expansions: 6_000,
                max_radius_x: 3 * REGION_SIDE,
                max_radius_y: 96,
                max_cost: 3_000,
            };
            let (out, w, _) = find_shortest_route(
                &view,
                &profile,
                |_, _| false,
                spawn,
                nearest.anchor,
                profile.interact_range + 1,
                budget,
            );
            (Some(out), w.map(|r| r.total_cost))
        }
    } else {
        (None, None)
    };

    let best_first = [left.first_action_cost, right.first_action_cost, cue.first_action_cost]
        .into_iter()
        .flatten()
        .min();

    WorldRecord {
        seed,
        size,
        province,
        generated,
        supported,
        grounded,
        swimming,
        flying,
        landmarks,
        left_first_action: left.first_action_cost,
        right_first_action: right.first_action_cost,
        cue_first_action: cue.first_action_cost,
        shortest_reachable_cost: shortest_cost,
        shortest_outcome,
        left_empty_gap: left.longest_empty_gap,
        right_empty_gap: right.longest_empty_gap,
        best_first_action: best_first,
    }
}

fn percentile(sorted: &[u32], num: usize, den: usize) -> Option<u32> {
    if sorted.is_empty() {
        return None;
    }
    let idx = ((sorted.len() - 1) * num) / den;
    Some(sorted[idx])
}

fn summarize(label: &str, recs: &[WorldRecord]) {
    let total = recs.len();
    let mut best_costs: Vec<u32> = recs.iter().filter_map(|r| r.best_first_action).collect();
    best_costs.sort_unstable();
    let mut oracle_costs: Vec<u32> = recs.iter().filter_map(|r| r.shortest_reachable_cost).collect();
    oracle_costs.sort_unstable();
    let reached = best_costs.len();
    let unresolved = total - reached;
    let total_gen: usize = recs.iter().map(|r| r.generated).sum();
    let total_sup: usize = recs.iter().map(|r| r.supported).sum();
    let total_gr: usize = recs.iter().map(|r| r.grounded).sum();
    let total_sw: usize = recs.iter().map(|r| r.swimming).sum();
    let total_fl: usize = recs.iter().map(|r| r.flying).sum();
    let total_lm: usize = recs.iter().map(|r| r.landmarks).sum();
    let mut oracle_outcomes: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut oracle_sampled = 0usize;
    for r in recs {
        if let Some(out) = r.shortest_outcome {
            oracle_sampled += 1;
            *oracle_outcomes.entry(out.label()).or_insert(0) += 1;
        }
    }
    let not_sampled = total - oracle_sampled;
    println!(
        "{{\"label\":\"{label}\",\"n\":{total},\"gen\":{total_gen},\"sup\":{total_sup},\"grounded\":{total_gr},\"swimming\":{total_sw},\"flying\":{total_fl},\"landmarks\":{total_lm},\"walk_reached\":{reached},\"walk_unresolved\":{unresolved},\"walk_p50\":{},\"walk_p90\":{},\"walk_p95\":{},\"walk_worst\":{},\"oracle_sampled\":{oracle_sampled},\"oracle_not_sampled\":{not_sampled},\"oracle_reached\":{},\"oracle_p50\":{},\"oracle_p90\":{},\"oracle_worst\":{},\"oracle_outcomes\":{:?}}}",
        percentile(&best_costs, 1, 2).map(|v| v.to_string()).unwrap_or_else(|| "null".into()),
        percentile(&best_costs, 9, 10).map(|v| v.to_string()).unwrap_or_else(|| "null".into()),
        percentile(&best_costs, 95, 100).map(|v| v.to_string()).unwrap_or_else(|| "null".into()),
        best_costs.last().map(|v| v.to_string()).unwrap_or_else(|| "null".into()),
        oracle_costs.len(),
        percentile(&oracle_costs, 1, 2).map(|v| v.to_string()).unwrap_or_else(|| "null".into()),
        percentile(&oracle_costs, 9, 10).map(|v| v.to_string()).unwrap_or_else(|| "null".into()),
        oracle_costs.last().map(|v| v.to_string()).unwrap_or_else(|| "null".into()),
        oracle_outcomes,
    );
}

fn paired_diff(label: &str, v1: &[WorldRecord], v2: &[WorldRecord]) {
    let mut improved = 0usize;
    let mut unchanged = 0usize;
    let mut regressed = 0usize;
    let mut worst_reg: Option<(i64, Size, Option<u32>, Option<u32>)> = None;
    for (a, b) in v1.iter().zip(v2.iter()) {
        let ca = a.best_first_action.unwrap_or(u32::MAX);
        let cb = b.best_first_action.unwrap_or(u32::MAX);
        if cb < ca {
            improved += 1;
        } else if cb == ca {
            unchanged += 1;
        } else {
            regressed += 1;
            let delta = cb.saturating_sub(ca);
            if worst_reg.as_ref().map_or(true, |(_, _, pa, pb)| {
                pb.unwrap_or(u32::MAX).saturating_sub(pa.unwrap_or(u32::MAX)) < delta
            }) {
                worst_reg = Some((a.seed, a.size, a.best_first_action, b.best_first_action));
            }
        }
    }
    println!(
        "PAIRED_DIFF {label}: improved={improved} unchanged={unchanged} regressed={regressed} worst_regression={worst_reg:?}"
    );
}

fn print_worst_5(label: &str, recs: &[WorldRecord]) {
    let mut sorted = recs.to_vec();
    sorted.sort_by_key(|r| (
        usize::from(r.best_first_action.is_some()),
        std::cmp::Reverse(r.best_first_action.unwrap_or(u32::MAX)),
        std::cmp::Reverse(r.left_empty_gap.max(r.right_empty_gap)),
        r.seed,
    ));
    println!("WORST_5_{label}:");
    for r in sorted.iter().take(5) {
        println!(
            "  seed={} size={:?} prov={} gen={} sup={} lm={} left={:?} right={:?} cue={:?} oracle={:?}({:?}) gap=({},{})",
            r.seed, r.size, r.province, r.generated, r.supported, r.landmarks,
            r.left_first_action, r.right_first_action, r.cue_first_action,
            r.shortest_reachable_cost, r.shortest_outcome.map(|o| o.label()),
            r.left_empty_gap, r.right_empty_gap
        );
    }
}

fn run_corpus(
    name: &str,
    items: &[(i64, Size, bool)],
    policy_arg: &str,
) {
    let do_v1 = matches!(policy_arg, "v1" | "compare");
    let do_v2 = matches!(policy_arg, "v2" | "compare");
    let v1 = if do_v1 {
        let recs: Vec<_> = items.iter().map(|&(s, sz, o)| probe_world(s, sz, PlacementPolicy::V1Legacy, o)).collect();
        summarize(&format!("v1_{name}"), &recs);
        if name != "regression_3584" {
            print_worst_5(&format!("V1_{name}"), &recs);
        }
        Some(recs)
    } else {
        None
    };
    let v2 = if do_v2 {
        let recs: Vec<_> = items.iter().map(|&(s, sz, o)| probe_world(s, sz, PlacementPolicy::V2Reachable, o)).collect();
        summarize(&format!("v2_{name}"), &recs);
        if name != "regression_3584" {
            print_worst_5(&format!("V2_{name}"), &recs);
        }
        Some(recs)
    } else {
        None
    };
    if let (Some(a), Some(b)) = (&v1, &v2) {
        paired_diff(name, a, b);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let corpus = args
        .windows(2)
        .find(|w| w[0] == "--corpus")
        .map(|w| w[1].as_str())
        .unwrap_or("tuning");
    let policy = args
        .windows(2)
        .find(|w| w[0] == "--policy")
        .map(|w| w[1].as_str())
        .unwrap_or("compare");

    if matches!(corpus, "tuning" | "all") {
        let items: Vec<_> = (10_000i64..10_064).map(|s| (s, Size::Tiny, true)).collect();
        run_corpus("tuning_tiny_64", &items, policy);
    }
    if matches!(corpus, "locked" | "all") {
        let items: Vec<_> = (90_000i64..90_064).map(|s| (s, Size::Tiny, true)).collect();
        run_corpus("locked_tiny_64", &items, policy);
    }
    if matches!(corpus, "regression" | "all") {
        let mut items = Vec::with_capacity(3584);
        for &size in &Size::ALL {
            for seed in -256i64..=255 {
                items.push((seed, size, seed.rem_euclid(16) == 0));
            }
        }
        run_corpus("regression_3584", &items, policy);
    }
}
