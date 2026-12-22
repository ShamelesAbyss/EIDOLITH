//! Exports coupled Operation Infinitum expedition audio (WAV) + before/after
//! RGB frames + a full lit Lumen cross-section over generated Cosmogenesis terrain.

use eidolith::genesis::Size;
use eidolith::infinitum_expedition::run_infinitum_expedition;
use eidolith::lumen_atmosphere::render_lit_cross_section_rgb;
use eidolith::resonance_acoustics::{write_pcm16_wav, ACOUSTIC_SAMPLE_RATE};
use eidolith::worldforge::cosmogenesis::descriptor::{ModifierFlags, WorldDescriptor};
use eidolith::worldforge::cosmogenesis::materials::CosmoMatter;
use eidolith::worldforge::cosmogenesis::pipeline::sample_cosmo_matter;
use eidolith::worldforge::cosmogenesis::plan::WorldPlan;
use eidolith::worldforge::overdrive::{LightEmitter, LightRgb, LightingField};
use std::env;
use std::fs;
use std::path::PathBuf;

fn write_ppm(path: &PathBuf, w: usize, h: usize, rgb: &[u8]) {
    let mut bytes = format!("P6\n{} {}\n255\n", w, h).into_bytes();
    bytes.extend_from_slice(rgb);
    fs::write(path, bytes).expect("write ppm");
}

fn main() {
    let out_dir = PathBuf::from(
        env::args()
            .nth(1)
            .unwrap_or_else(|| "D:/eidolith-infinitum/evidence".into()),
    );
    fs::create_dir_all(&out_dir).expect("create output dir");

    let exp = run_infinitum_expedition(20261220, Size::Tiny, true);
    assert!(exp.lighting_parity_exact, "incremental lighting parity MUST hold");

    write_pcm16_wav(
        &out_dir.join("infinitum_expedition_audio.wav"),
        &exp.stereo_audio,
        ACOUSTIC_SAMPLE_RATE,
    )
    .expect("write expedition wav");
    write_ppm(&out_dir.join("infinitum_expedition_before.ppm"), exp.width, exp.height, &exp.before_rgb);
    write_ppm(&out_dir.join("infinitum_expedition_after.ppm"), exp.width, exp.height, &exp.after_rgb);

    // Full Lumen lit world cross-section (256x128) showing seamless deep furnace + colored emitters
    let plan = WorldPlan::build(WorldDescriptor::new(Size::Tiny, 20261220, ModifierFlags::FAULT_SEASON));
    let w = 256usize;
    let h = 128usize;
    let x0 = -(w as i32 / 2);
    let y0 = (plan.sea_y - 32).max(0);
    let mut lf = LightingField::new(x0, y0, w, h, LightRgb { r: 215, g: 228, b: 255 });
    lf.add_emitter(LightEmitter { id: 1, x: x0 + 64, y: y0 + 78, color: LightRgb { r: 255, g: 132, b: 48 } });
    lf.add_emitter(LightEmitter { id: 2, x: x0 + 188, y: y0 + 72, color: LightRgb { r: 120, g: 185, b: 255 } });
    lf.rebuild_reference(|wx, wy| {
        if plan.descriptor.contains(wx, wy) {
            let m = sample_cosmo_matter(&plan, wx, wy);
            if m == CosmoMatter::Air { 18 } else if m == CosmoMatter::Water { 42 } else { 220 }
        } else {
            18
        }
    });
    let lit = render_lit_cross_section_rgb(&plan, &lf, x0, y0, w, h, 0.46);
    write_ppm(&out_dir.join("infinitum_lumen_lit.ppm"), w, h, &lit);

    println!(
        "INFINITUM_EXPEDITION_DEMO_PASS seed={} parity={} drained={} fractured={} events={:?}",
        exp.seed, exp.lighting_parity_exact, exp.water_drained, exp.link_fractured, exp.causal_events
    );
}
