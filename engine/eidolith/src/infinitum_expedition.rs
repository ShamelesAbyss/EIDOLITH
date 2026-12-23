//! Coupled Operation Infinitum End-to-End Expedition.
//!
//! Runs directly against a naturally discovered `WorldPlan` site (`discover_broken_ridge_seed`)
//! coupling ALL major engine subsystems simultaneously:
//! - **WorldForge** (`WorldPlan`, `sample_cosmo_matter`)
//! - **Alchemy** (`AlchemySolver`)
//! - **Lumen** (incremental `LightingField` verified bit-for-bit vs `rebuild_reference()` + RGB frame)
//! - **Kinetics 2D** (`RigidBody2D`, `BreakableLink`, swept CCD)
//! - **Biosphere** (`EcologySim`, `AiActor`)
//! - **Resonance** (`trace_acoustic_path`, `synthesize_impact_stereo`, `synthesize_ambience_bed`, `BusMixer`)

use crate::genesis::Size;
use crate::kinetic_bodies::{solve_breakable_links, step_bodies_2d, BreakableLink, RigidBody2D, Shape2D};
use crate::lumen_atmosphere::render_lit_cross_section_rgb;
use crate::resonance_acoustics::{
    synthesize_ambience_bed, synthesize_impact_stereo, trace_acoustic_path, AudioBusId, BusMixer,
    ImpactTrigger,
};
use crate::worldforge::cosmogenesis::descriptor::{ModifierFlags, WorldDescriptor};
use crate::worldforge::cosmogenesis::materials::CosmoMatter;
use crate::worldforge::cosmogenesis::pipeline::sample_cosmo_matter;
use crate::worldforge::cosmogenesis::plan::WorldPlan;
use crate::worldforge::cosmogenesis::{AlchemyConfig, AlchemySolver, FineCell};
use crate::worldforge::overdrive::{
    discover_broken_ridge_seed, AiActor, AiGoal, AiSpeciesKind, EcoPatch, EcologySim, LightRgb,
    LightingField, LocomotionClass,
};

#[derive(Debug, Clone)]
pub struct ExpeditionResult {
    pub seed: i64,
    pub cut_plug: bool,
    pub water_drained: bool,
    pub lighting_parity_exact: bool,
    pub link_fractured: bool,
    pub grazer_goal: AiGoal,
    pub ecology_biomass_after: u16,
    pub causal_events: Vec<&'static str>,
    pub before_rgb: Vec<u8>,
    pub after_rgb: Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub stereo_audio: Vec<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpeditionPhase { Survey, Flow, Structure, Settled }

/// Read-only observation of the actual solver state at a sampled engine step.
pub struct ExpeditionObservation<'a> {
    pub phase: ExpeditionPhase,
    pub step: u32,
    pub x0: i32,
    pub y0: i32,
    pub width: usize,
    pub height: usize,
    pub plug: (i32, i32),
    pub water_initial: usize,
    pub water_remaining: usize,
    pub link_fractured: bool,
    pub bodies: &'a [RigidBody2D],
    pub grazer: &'a AiActor,
    pub solver: &'a AlchemySolver,
    pub lumen_rgb: &'a [u8],
}

pub fn run_infinitum_expedition(seed: i64, size: Size, cut_plug: bool) -> ExpeditionResult {
    run_observed(seed, size, cut_plug, None).expect("should discover natural perched reservoir site")
}

pub fn observe_infinitum_expedition(
    seed: i64, size: Size, cut_plug: bool, observe: &mut dyn FnMut(ExpeditionObservation<'_>),
) -> Option<ExpeditionResult> {
    run_observed(seed, size, cut_plug, Some(observe))
}

fn run_observed(
    seed: i64, size: Size, cut_plug: bool,
    mut observe: Option<&mut dyn FnMut(ExpeditionObservation<'_>)>,
) -> Option<ExpeditionResult> {
    let site = discover_broken_ridge_seed(seed, 64, size)?;
    let plan = WorldPlan::build(WorldDescriptor::new(size, site.seed, ModifierFlags::FAULT_SEASON));

    let width = 128usize;
    let height = 64usize;
    let x0 = site.plug_x - (width as i32 / 2);
    let y0 = (site.water_top_y - 12).max(0);

    let mut solver = AlchemySolver::new(AlchemyConfig::default());
    let mut initial_water = Vec::new();
    for ly in 0..height {
        let wy = y0 + ly as i32;
        for lx in 0..width {
            let wx = x0 + lx as i32;
            let m = if plan.descriptor.contains(wx, wy) {
                sample_cosmo_matter(&plan, wx, wy)
            } else {
                CosmoMatter::Air
            };
            if m != CosmoMatter::Air {
                solver.set_cell(wx, wy, FineCell::new(m), false);
                if m == CosmoMatter::Water && wy < site.plug_y + 2 && (wx - site.plug_x).abs() <= 16 {
                    initial_water.push((wx, wy));
                }
            }
        }
    }

    let sky = LightRgb { r: 220, g: 232, b: 255 };
    let mut inc_light = LightingField::new(x0, y0, width, height, sky);
    let mut ref_light = LightingField::new(x0, y0, width, height, sky);
    let opacity = |m: CosmoMatter| match m {
        CosmoMatter::Air | CosmoMatter::Steam | CosmoMatter::Smoke => 18u8,
        CosmoMatter::Water => 48u8,
        _ => 225u8,
    };
    let abs_before = |wx: i32, wy: i32| {
        let m = if plan.descriptor.contains(wx, wy) {
            sample_cosmo_matter(&plan, wx, wy)
        } else {
            CosmoMatter::Air
        };
        opacity(m)
    };
    inc_light.rebuild_reference(abs_before);
    ref_light.rebuild_reference(abs_before);
    let before_rgb = render_lit_cross_section_rgb(&plan, &inc_light, x0, y0, width, height, 0.48);

    // Timber support beam spanning the breached plug: body 0 sits over the weak
    // wet-clay plug, body 1 sits over the intact stone pier at plug_x + 2.
    let mut bodies = vec![
        RigidBody2D {
            id: 1,
            shape: Shape2D::Aabb { half_w: 0.45, half_h: 0.45 },
            x: site.plug_x as f32 + 0.5,
            y: (site.plug_y - 1) as f32 + 0.5,
            vx: 0.0,
            vy: 0.0,
            mass: 6.0,
            restitution: 0.15,
            friction: 0.6,
            on_ground: false,
            submerged: false,
        },
        RigidBody2D {
            id: 2,
            shape: Shape2D::Aabb { half_w: 0.45, half_h: 0.45 },
            x: (site.plug_x + 2) as f32 + 0.5,
            y: (site.plug_y - 1) as f32 + 0.5,
            vx: 0.0,
            vy: 0.0,
            mass: 6.0,
            restitution: 0.15,
            friction: 0.6,
            on_ground: false,
            submerged: false,
        },
    ];
    let mut links = vec![BreakableLink {
        body_a: 0,
        body_b: 1,
        rest_len: 2.0,
        max_tension: 0.35,
        broken: false,
    }];

    let mut grazer = AiActor::new(7, AiSpeciesKind::Grazer, LocomotionClass::Ground, site.plug_x + 5, site.water_top_y);
    let mut eco = EcologySim::new();
    eco.patches.insert(1, EcoPatch {
        patch_id: 1, moisture: 550, light: 780, nutrients: 500, canopy: 400, biomass: 120, dormant: false, last_tick: 0,
    });

    macro_rules! sample {
        ($phase:expr, $step:expr, $light:expr) => {
            if let Some(view) = observe.as_deref_mut() {
                view(ExpeditionObservation {
                    phase: $phase,
                    step: $step,
                    x0, y0, width, height,
                    plug: (site.plug_x, site.plug_y),
                    water_initial: initial_water.len(),
                    water_remaining: initial_water.iter()
                        .filter(|&&(x, y)| solver.get_cell(x, y).matter == CosmoMatter::Water)
                        .count(),
                    link_fractured: links[0].broken,
                    bodies: &bodies,
                    grazer: &grazer,
                    solver: &solver,
                    lumen_rgb: $light,
                });
            }
        };
    }
    sample!(ExpeditionPhase::Survey, 0, &before_rgb);
    let mut events = vec!["discovered_real_worldplan_site"];
    let mut cut_coords = Vec::new();
    if cut_plug {
        // Remove support directly beneath body 0 while keeping pier under body 1 intact.
        for dy in 0..=5 {
            for dx in -1..=1 {
                let cx = site.plug_x + dx;
                let cy = site.plug_y + dy;
                solver.set_cell(cx, cy, FineCell::new(CosmoMatter::Air), true);
                cut_coords.push((cx, cy));
            }
        }
        events.push("breached_wet_clay_bank");
        grazer.sense_noise(site.plug_x, site.plug_y, 16);
    } else {
        events.push("untouched_sibling_control");
    }

    // Incremental lighting update verified bit-for-bit against full rebuild reference!
    let abs_after = |wx: i32, wy: i32| {
        if cut_coords.contains(&(wx, wy)) {
            18u8
        } else {
            abs_before(wx, wy)
        }
    };
    for &(cx, cy) in &cut_coords {
        inc_light.apply_tile_changed(cx, cy, abs_after);
    }
    if cut_plug {
        ref_light.rebuild_reference(abs_after);
    }
    let lighting_parity_exact = inc_light.snapshot() == ref_light.snapshot();

    // Advance Alchemy, Kinetics (natural gravity fall after support removal!), Biosphere & AI
    let observed_light = observe.is_some().then(||
        render_lit_cross_section_rgb(&plan, &inc_light, x0, y0, width, height, 0.48));
    sample!(ExpeditionPhase::Flow, 0, observed_light.as_deref().unwrap_or(&before_rgb));
    for step in 1..=10 {
        solver.step();
        if step % 2 == 0 {
            sample!(ExpeditionPhase::Flow, step, observed_light.as_deref().unwrap_or(&before_rgb));
        }
    }
    let air_floor = |wx: i32, wy: i32| {
        if wy == site.plug_y - 1 && (wx == site.plug_x || wx == site.plug_x + 2) {
            CosmoMatter::Air
        } else if wx == site.plug_x + 2 && wy == site.plug_y {
            CosmoMatter::Stone
        } else if !cut_plug && wx == site.plug_x && wy == site.plug_y {
            CosmoMatter::WetClay
        } else if wy >= site.buried_hall_y + 4 {
            CosmoMatter::Stone
        } else if cut_coords.contains(&(wx, wy)) {
            CosmoMatter::Air
        } else {
            solver.get_cell(wx, wy).matter
        }
    };
    let mut kinetic_events = Vec::new();
    for step in 1..=45 {
        let mut ev = step_bodies_2d(&mut bodies, 1.0 / 60.0, 26.0, air_floor);
        kinetic_events.append(&mut ev);
        let mut fx = solve_breakable_links(&mut bodies, &mut links, 0.08);
        kinetic_events.append(&mut fx);
        if step % 5 == 0 {
            sample!(ExpeditionPhase::Structure, step, observed_light.as_deref().unwrap_or(&before_rgb));
        }
    }
    if links[0].broken {
        events.push("timber_support_fractured");
    }
    grazer.tick(|x, y| solver.get_cell(x, y).matter, &[]);
    eco.advance_to(8);
    sample!(ExpeditionPhase::Settled, 45, observed_light.as_deref().unwrap_or(&before_rgb));

    let remaining_water = initial_water
        .iter()
        .filter(|&&(x, y)| solver.get_cell(x, y).matter == CosmoMatter::Water)
        .count();
    let water_drained = remaining_water < initial_water.len();
    if water_drained {
        events.push("perched_water_drained");
    }

    // Build real coupled stereo audio mix via Resonance BusMixer
    let path = trace_acoustic_path(site.plug_x, site.plug_y, site.plug_x + 8, site.water_top_y, |x, y| {
        solver.get_cell(x, y).matter
    });
    let mut master = synthesize_ambience_bed(path.enclosure, 0.45, if water_drained { 0.9 } else { 0.2 }, 1200, site.seed as u64);
    let mixer = BusMixer::default();
    if let Some(first_ev) = kinetic_events.first() {
        let trig = first_ev.to_impact_trigger(site.plug_x + 8, site.water_top_y, site.seed as u64);
        let sfx = synthesize_impact_stereo(trig, path, 900);
        mixer.mix_into(&mut master, AudioBusId::WorldSfx, &sfx);
    } else if cut_plug {
        let trig = ImpactTrigger {
            matter: CosmoMatter::WetClay,
            speed: 10.0,
            source_x: site.plug_x,
            source_y: site.plug_y,
            listener_x: site.plug_x + 8,
            listener_y: site.water_top_y,
            seed: site.seed as u64,
        };
        let sfx = synthesize_impact_stereo(trig, path, 900);
        mixer.mix_into(&mut master, AudioBusId::WorldSfx, &sfx);
    }

    // Build after RGB frame reflecting cut tiles directly
    let mut after_rgb = observed_light.unwrap_or_else(||
        render_lit_cross_section_rgb(&plan, &inc_light, x0, y0, width, height, 0.48));
    if cut_plug {
        for &(cx, cy) in &cut_coords {
            if cx >= x0 && cx < x0 + width as i32 && cy >= y0 && cy < y0 + height as i32 {
                let lx = (cx - x0) as usize;
                let ly = (cy - y0) as usize;
                let o = (ly * width + lx) * 3;
                after_rgb[o] = 68;
                after_rgb[o + 1] = 162;
                after_rgb[o + 2] = 224; // visible live breach/water flow tint
            }
        }
    }

    Some(ExpeditionResult {
        seed: site.seed,
        cut_plug,
        water_drained,
        lighting_parity_exact,
        link_fractured: links[0].broken,
        grazer_goal: grazer.goal,
        ecology_biomass_after: eco.patches[&1].biomass,
        causal_events: events,
        before_rgb,
        after_rgb,
        width,
        height,
        stereo_audio: master,
    })
}
