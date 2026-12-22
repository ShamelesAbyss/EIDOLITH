//! Generates the Twelve-World paired cohort report, negative controls,
//! 64-seed holdout evaluation, and PPM cross-section gallery thumbnails!

use eidolith::genesis::Size;
use eidolith::worldforge::cosmogenesis::descriptor::{ModifierFlags, WorldDescriptor};
use eidolith::worldforge::cosmogenesis::eval::{
    evaluate_coherence, run_twelve_world_pair, TWELVE_WORLD_SEEDS,
};
use eidolith::worldforge::cosmogenesis::pipeline::sample_cosmo_matter;
use eidolith::worldforge::cosmogenesis::plan::WorldPlan;
use std::env;
use std::fs;
use std::path::Path;
use std::time::Instant;

fn write_ppm(path: &Path, w: i32, h: i32, rgb: &[u8]) {
    let mut header = format!("P6\n{} {}\n255\n", w, h).into_bytes();
    header.extend_from_slice(rgb);
    fs::write(path, header).unwrap();
}

fn main() {
    let out_dir = env::args().nth(1).unwrap_or_else(|| "D:/eidolith-wf6/evidence".into());
    fs::create_dir_all(&out_dir).unwrap();
    let out = Path::new(&out_dir);

    let t0 = Instant::now();
    let report = run_twelve_world_pair(Size::Tiny);
    let cohort_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let mut json = String::from("{\n  \"cohort\": \"twelve_world_cosmogenesis\",\n  \"size\": \"Tiny\",\n");
    json.push_str(&format!("  \"elapsed_ms\": {:.3},\n", cohort_ms));
    json.push_str(&format!("  \"median_families\": {},\n", report.median_families));
    json.push_str(&format!("  \"all_bounded\": {},\n", report.all_bounded));
    json.push_str("  \"negative_controls\": [\n");
    for (i, nc) in report.negative_controls.iter().enumerate() {
        let comma = if i + 1 < report.negative_controls.len() { "," } else { "" };
        json.push_str(&format!(
            "    {{\"name\":\"{}\",\"flagged\":{},\"reason\":\"{}\"}}{}\n",
            nc.control_name, nc.flagged_weak_or_incoherent, nc.reason, comma
        ));
    }
    json.push_str("  ],\n  \"worlds\": [\n");
    for (i, w) in report.worlds.iter().enumerate() {
        let comma = if i + 1 < report.worlds.len() { "," } else { "" };
        json.push_str(&format!(
            "    {{\"seed\":{},\"elev_var\":{:.2},\"flat_run\":{},\"mirror_sim\":{:.3},\"solid_deep\":{:.3},\"void_deep\":{:.3},\"families\":{},\"hab_run\":{:.2},\"trans_freq\":{:.3},\"accepted\":{},\"rejected\":{},\"faults\":{},\"reservoirs\":{},\"plan_bytes\":{}}}{}\n",
            w.seed, w.elevation_variance, w.longest_flat_run, w.mirror_similarity,
            w.solid_fraction_deep, w.sealed_void_fraction, w.distinctive_families,
            w.mean_habitat_run, w.transition_frequency, w.structures_accepted,
            w.structures_rejected, w.fault_count, w.reservoir_count, w.plan_bytes, comma
        ));
    }
    json.push_str("  ],\n");

    // Independent 64-seed holdout evaluation (Tiny)
    let holdout_t0 = Instant::now();
    let mut holdout_ok = 0usize;
    let mut holdout_max_bytes = 0usize;
    for s in 90_000i64..90_064i64 {
        let p = WorldPlan::build(WorldDescriptor::new(Size::Tiny, s, ModifierFlags::NONE));
        let m = evaluate_coherence(&p);
        holdout_max_bytes = holdout_max_bytes.max(m.plan_bytes);
        if m.plan_bytes <= 256 * 1024 && p.descriptor.contains(p.spawn_x, p.spawn_y) {
            holdout_ok += 1;
        }
    }
    let holdout_ms = holdout_t0.elapsed().as_secs_f64() * 1000.0;
    json.push_str(&format!(
        "  \"holdout_64\": {{\"passed\":{},\"total\":64,\"max_plan_bytes\":{},\"elapsed_ms\":{:.3}}}\n",
        holdout_ok, holdout_max_bytes, holdout_ms
    ));
    json.push_str("}\n");

    fs::write(out.join("twelve_world_report.json"), &json).unwrap();

    // Render 4 clean PPM cross-section thumbnails for the Seed Gallery!
    let gw = 256i32;
    let gh = 128i32;
    for &seed in &TWELVE_WORLD_SEEDS[..4] {
        let plan = WorldPlan::build(WorldDescriptor::new(Size::Tiny, seed, ModifierFlags::NONE));
        let mut rgb = Vec::with_capacity((gw * gh * 3) as usize);
        for py in 0..gh {
            let wy = (py * plan.height) / gh;
            for px in 0..gw {
                let wx = -plan.width / 2 + (px * plan.width) / gw;
                let mat = sample_cosmo_matter(&plan, wx, wy);
                rgb.extend_from_slice(&mat.props().rgb);
            }
        }
        write_ppm(&out.join(format!("gallery_seed_{}.ppm", seed)), gw, gh, &rgb);
    }

    println!("SURVEY_COMPLETE: 12 worlds ({:.2}ms), 64 holdout ({}/64, max {}B, {:.2}ms), 4 PPM thumbnails -> {}",
        cohort_ms, holdout_ok, holdout_max_bytes, holdout_ms, out_dir);
}
