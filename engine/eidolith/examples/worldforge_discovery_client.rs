//! Reference host client demonstrating the WorldForge III discovery adoption contract.
//!
//! Shows how a game host (e.g. Vesperwake v0.0.4) queries support, reachability under
//! named traversal profiles, and gameplay eligibility through a custom `InteractionPolicy`
//! without coupling the engine to game-specific lore, recipes, or loot.

use eidolith::genesis::Size;
use eidolith::worldforge::discovery::{
    evaluate_opportunity, fauna_opportunity, is_fauna_supported, is_landmark_supported,
    landmark_opportunity, resolve_spawn, verify_witness, ContinentalWorldView, InteractionPolicy,
    Opportunity, OpportunityKind, SearchBudget, TileWorld, TraversalProfile, WorthwhileDecision,
};
use eidolith::worldforge::population::{query_with_policy, PlacementPolicy, Region, REGION_SIDE};
use eidolith::worldforge::{Profile, WorldKey};

/// Example host-defined policy (in production this lives in the game repo, not EIDOLITH).
struct ExampleGamePolicy {
    player_has_tool_tier: u8,
}

impl InteractionPolicy for ExampleGamePolicy {
    fn evaluate(&self, opportunity: &Opportunity) -> WorthwhileDecision {
        match opportunity.kind {
            OpportunityKind::VisibleClue => WorthwhileDecision::NotWorthwhile("ambient_clue"),
            OpportunityKind::GatedLandmark if self.player_has_tool_tier < 2 => {
                WorthwhileDecision::RequiresPrerequisite(2)
            }
            _ if opportunity.required_tool_tier > self.player_has_tool_tier => {
                WorthwhileDecision::RequiresPrerequisite(opportunity.required_tool_tier)
            }
            _ => WorthwhileDecision::Worthwhile("host_eligible"),
        }
    }
}

fn main() {
    let seed: i64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(10_022);
    let key = WorldKey {
        id: [0x42; 16],
        seed,
        size: Size::Tiny,
    };
    let view = ContinentalWorldView::new(key, 1);
    let stamp = view.stamp();

    println!("host_client seed={seed} profile=Continental policy=V2Reachable");
    for traversal in TraversalProfile::all_reference() {
        let Some(spawn) = resolve_spawn(&view, 0, &traversal) else {
            println!("  profile={} no_valid_spawn", traversal.name);
            continue;
        };
        let host_policy = ExampleGamePolicy {
            player_has_tool_tier: traversal.tool_tier,
        };
        let center = Region::containing(spawn.0, spawn.1);
        let mut opps = Vec::new();
        for ry in (center.y - 1).max(0)..=(center.y + 1) {
            for rx in (center.x - 2)..=(center.x + 2) {
                if let Some(pop) = query_with_policy(
                    key,
                    Profile::Continental,
                    Region { x: rx, y: ry },
                    PlacementPolicy::V2Reachable,
                ) {
                    for c in pop.fauna.into_iter().flatten() {
                        opps.push((fauna_opportunity(c), is_fauna_supported(&view, c)));
                    }
                    if let Some(lm) = pop.landmark {
                        opps.push((landmark_opportunity(lm), is_landmark_supported(&view, lm)));
                    }
                }
            }
        }
        let target = opps
            .into_iter()
            .filter(|(o, sup)| *sup && o.kind.is_actionable())
            .min_by_key(|(o, _)| (o.anchor.0 - spawn.0).abs() + (o.anchor.1 - spawn.1).abs());

        if let Some((opp, supported)) = target {
            let assess = evaluate_opportunity(
                &view,
                &traversal,
                |_, _| false,
                &host_policy,
                spawn,
                opp,
                supported,
                SearchBudget {
                    max_expansions: 6_000,
                    max_radius_x: 3 * REGION_SIDE,
                    max_radius_y: 96,
                    max_cost: 3_000,
                },
            );
            let replay_ok = assess
                .route
                .as_ref()
                .map(|w| verify_witness(&view, &traversal, |_, _| false, w, stamp).is_ok());
            println!(
                "  profile={} spawn={spawn:?} target={}@{:?} supported={} outcome={} reachable={} replay_ok={:?} can_exit={:?} host_decision={:?}",
                traversal.name,
                assess.opportunity.label,
                assess.opportunity.anchor,
                assess.supported,
                assess.outcome.label(),
                assess.reachable,
                replay_ok,
                assess.can_exit,
                assess.worthwhile,
            );
        } else {
            println!("  profile={} spawn={spawn:?} no_supported_actionable_target", traversal.name);
        }
    }
}
