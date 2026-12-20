//! Generates matched unannotated and route-overlay PPM atlases for WorldForge discovery review.
//! Never paints concealed ore through rock. Preserves exact coordinates across chunk/region seams.
//!
//! Usage:
//!   cargo run --release --example worldforge_discovery_atlas -- <output_dir> [seed1 seed2 ...]

use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

use eidolith::chunk::CHUNK_SIDE;
use eidolith::genesis::{Matter, Size};
use eidolith::worldforge::discovery::{
    fauna_opportunity, find_shortest_route, is_fauna_supported, is_landmark_supported,
    landmark_opportunity, resolve_spawn, run_blind_walk, ContinentalWorldView, Opportunity,
    OpportunityKind, SearchBudget, TraversalProfile, WalkStrategy,
};
use eidolith::worldforge::population::{query_with_policy, PlacementPolicy, Region, REGION_SIDE};
use eidolith::worldforge::{Profile, WorldKey};

fn matter_rgb(m: Matter) -> [u8; 3] {
    match m {
        Matter::Air => [28, 32, 54],
        Matter::Water => [38, 108, 178],
        Matter::Lava => [230, 88, 34],
        Matter::Soil => [102, 74, 52],
        Matter::Stone => [96, 100, 114],
        Matter::Ice => [170, 214, 238],
        Matter::Reef => [82, 162, 148],
        Matter::Sand => [198, 176, 128],
        Matter::Aetherstone => [156, 134, 210],
        Matter::Obsidian => [44, 34, 56],
        Matter::Bedrock => [18, 18, 22],
    }
}

fn write_ppm(path: &Path, width: usize, height: usize, rgb: &[u8]) -> std::io::Result<()> {
    let mut f = File::create(path)?;
    write!(f, "P6\n{width} {height}\n255\n")?;
    f.write_all(rgb)?;
    Ok(())
}

fn put_px(buf: &mut [u8], w: usize, h: usize, x: i32, y: i32, color: [u8; 3]) {
    if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
        let i = (y as usize * w + x as usize) * 3;
        buf[i..i + 3].copy_from_slice(&color);
    }
}

fn render_pair(
    out_dir: &Path,
    tag: &str,
    seed: i64,
    size: Size,
    policy: PlacementPolicy,
    width: i32,
    height: i32,
) {
    let key = WorldKey { id: [4; 16], seed, size };
    let view = ContinentalWorldView::new(key, 1);
    let profile = TraversalProfile::new_traveler();
    let Some(spawn) = resolve_spawn(&view, 0, &profile) else {
        eprintln!("atlas: skip seed={seed} ({policy:?}), no valid spawn");
        return;
    };

    // Intentionally allow odd sizes and chunk-edge origins to guard against off-by-one rendering.
    let left = spawn.0 - width / 2;
    let top = spawn.1 - (height * 2) / 5;
    let w = width as usize;
    let h = height as usize;
    let mut plain = vec![0u8; w * h * 3];

    for dy in 0..height {
        for dx in 0..width {
            let wx = left + dx;
            let wy = top + dy;
            let color = view
                .terrain
                .cell(wx, wy)
                .map(|c| matter_rgb(c.matter))
                .unwrap_or([12, 8, 16]);
            put_px(&mut plain, w, h, dx, dy, color);
        }
    }

    let mut overlay = plain.clone();

    // Faint vertical chunk/region seam ticks at top & bottom borders.
    for dx in 0..width {
        let wx = left + dx;
        if wx.rem_euclid(REGION_SIDE) == 0 {
            put_px(&mut overlay, w, h, dx, 0, [140, 120, 210]);
            put_px(&mut overlay, w, h, dx, 1, [140, 120, 210]);
            put_px(&mut overlay, w, h, dx, height - 1, [140, 120, 210]);
        } else if wx.rem_euclid(CHUNK_SIDE) == 0 {
            put_px(&mut overlay, w, h, dx, 0, [90, 90, 120]);
        }
    }

    // Gather supported surface opportunities (never concealed ore!).
    let center = Region::containing(spawn.0, spawn.1);
    let mut opps: Vec<Opportunity> = Vec::new();
    for ry in (center.y - 2).max(0)..=(center.y + 2) {
        for rx in (center.x - 3)..=(center.x + 3) {
            if let Some(pop) = query_with_policy(key, Profile::Continental, Region { x: rx, y: ry }, policy) {
                for c in pop.fauna.into_iter().flatten() {
                    if is_fauna_supported(&view, c) {
                        opps.push(fauna_opportunity(c));
                    }
                }
                if let Some(lm) = pop.landmark {
                    if is_landmark_supported(&view, lm) {
                        opps.push(landmark_opportunity(lm));
                    }
                }
            }
        }
    }

    // Blind walk trail (RightFirst = cyan, LeftFirst = amber).
    let right_walk = run_blind_walk(&view, &profile, &opps, spawn, WalkStrategy::RightFirst, 120, 14);
    let left_walk = run_blind_walk(&view, &profile, &opps, spawn, WalkStrategy::LeftFirst, 120, 14);
    for &(wx, wy) in &left_walk.trail {
        put_px(&mut overlay, w, h, wx - left, wy - top, [245, 180, 65]);
    }
    for &(wx, wy) in &right_walk.trail {
        put_px(&mut overlay, w, h, wx - left, wy - top, [64, 224, 238]);
    }

    // Verified shortest route to nearest actionable opportunity (magenta marker at goal).
    if let Some(nearest) = opps
        .iter()
        .filter(|o| o.kind.is_actionable() && o.required_tool_tier <= profile.tool_tier)
        .min_by_key(|o| (o.anchor.0 - spawn.0).abs() + (o.anchor.1 - spawn.1).abs())
    {
        let budget = SearchBudget {
            max_expansions: 6_000,
            max_radius_x: 3 * REGION_SIDE,
            max_radius_y: 96,
            max_cost: 3_000,
        };
        let (out, witness, _) = find_shortest_route(
            &view,
            &profile,
            |_, _| false,
            spawn,
            nearest.anchor,
            profile.interact_range + 1,
            budget,
        );
        if let Some(w_route) = witness {
            // Mark goal endpoint.
            let gx = w_route.goal.0 - left;
            let gy = w_route.goal.1 - top;
            for oy in -1..=1 {
                for ox in -1..=1 {
                    put_px(&mut overlay, w, h, gx + ox, gy + oy, [255, 80, 210]);
                }
            }
        }
        eprintln!(
            "atlas {tag}: seed={seed} policy={policy:?} spawn={spawn:?} nearest={:?} oracle={:?} left={:?} right={:?}",
            nearest.anchor,
            out.label(),
            left_walk.first_action_cost,
            right_walk.first_action_cost
        );
    }

    // Draw opportunity anchors (green = actionable, white = clue, gold = landmark).
    for o in &opps {
        let color = match o.kind {
            OpportunityKind::ReachableLandmark | OpportunityKind::GatedLandmark => [255, 224, 86],
            OpportunityKind::VisibleClue => [210, 218, 232],
            _ => [82, 236, 134],
        };
        let sx = o.anchor.0 - left;
        let sy = o.anchor.1 - top;
        put_px(&mut overlay, w, h, sx, sy, color);
        put_px(&mut overlay, w, h, sx, sy - 1, color);
    }

    // Spawn crosshair (bright red).
    let spx = spawn.0 - left;
    let spy = spawn.1 - top;
    for d in -2..=2 {
        put_px(&mut overlay, w, h, spx + d, spy, [255, 72, 72]);
        put_px(&mut overlay, w, h, spx, spy + d, [255, 72, 72]);
    }

    let plain_path = out_dir.join(format!("{tag}_plain.ppm"));
    let route_path = out_dir.join(format!("{tag}_route.ppm"));
    write_ppm(&plain_path, w, h, &plain).expect("write plain ppm");
    write_ppm(&route_path, w, h, &overlay).expect("write route ppm");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = args.get(1).map(String::as_str).unwrap_or("/tmp/wf_discovery_atlas");
    let out_dir = Path::new(out);
    fs::create_dir_all(out_dir).expect("create atlas output dir");

    let seeds: Vec<i64> = if args.len() > 2 {
        args[2..]
            .iter()
            .map(|s| s.parse().expect("seed must be i64"))
            .collect()
    } else {
        // Default: worst baseline tuning seeds + held-out locked seeds.
        vec![10_022, 10_030, 10_015, 10_010, 10_016, 90_000, 90_001]
    };

    // Odd dimensions exercise non-multiple-of-chunk alignment honestly.
    for seed in seeds {
        render_pair(
            out_dir,
            &format!("seed_{seed}_v1"),
            seed,
            Size::Tiny,
            PlacementPolicy::V1Legacy,
            193,
            97,
        );
        render_pair(
            out_dir,
            &format!("seed_{seed}_v2"),
            seed,
            Size::Tiny,
            PlacementPolicy::V2Reachable,
            193,
            97,
        );
    }
    println!("WORLDFORGE_DISCOVERY_ATLAS_DONE dir={}", out_dir.display());
}
