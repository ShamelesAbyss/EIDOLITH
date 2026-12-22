//! Resonance Audio Lab — exports three deterministic terrain-conditioned WAV renders.

use eidolith::resonance_acoustics::{
    synthesize_impact_stereo, trace_acoustic_path, write_pcm16_wav, ImpactTrigger,
    ACOUSTIC_SAMPLE_RATE,
};
use eidolith::worldforge::cosmogenesis::materials::CosmoMatter;
use std::env;
use std::fs;
use std::path::PathBuf;

fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f32 = samples.iter().map(|s| s * s).sum();
    (sum / samples.len() as f32).sqrt()
}

fn main() {
    let out_dir = PathBuf::from(
        env::args()
            .nth(1)
            .unwrap_or_else(|| "D:/eidolith-infinitum/evidence".to_string()),
    );
    fs::create_dir_all(&out_dir).expect("create wav output dir");

    let trigger = ImpactTrigger {
        matter: CosmoMatter::Stone,
        speed: 12.0,
        source_x: 0,
        source_y: 0,
        listener_x: 10,
        listener_y: 0,
        seed: 20261222,
    };

    // 1. Open surface (no wall between source and listener, open sky above)
    let open_path = trace_acoustic_path(0, 0, 10, 0, |_, y| {
        if y > 1 { CosmoMatter::Topsoil } else { CosmoMatter::Air }
    });
    let open_buf = synthesize_impact_stereo(trigger, open_path, 900);
    let p_open = out_dir.join("open_surface_impact.wav");
    write_pcm16_wav(&p_open, &open_buf, ACOUSTIC_SAMPLE_RATE).expect("write open wav");

    // 2. Occluded behind a thick stone wall
    let occ_path = trace_acoustic_path(0, 0, 10, 0, |x, y| {
        if (3..=6).contains(&x) && y.abs() <= 4 {
            CosmoMatter::Stone
        } else if y > 2 {
            CosmoMatter::Topsoil
        } else {
            CosmoMatter::Air
        }
    });
    let occ_buf = synthesize_impact_stereo(trigger, occ_path, 900);
    let p_occ = out_dir.join("occluded_stone_wall.wav");
    write_pcm16_wav(&p_occ, &occ_buf, ACOUSTIC_SAMPLE_RATE).expect("write occluded wav");

    // 3. Buried enclosed cavern chamber (strong reverb reflections)
    let cav_path = trace_acoustic_path(0, 0, 10, 0, |x, y| {
        if x.abs() >= 12 || y.abs() >= 4 {
            CosmoMatter::Basalt
        } else {
            CosmoMatter::Air
        }
    });
    let cav_buf = synthesize_impact_stereo(
        ImpactTrigger { matter: CosmoMatter::CrystalHost, ..trigger },
        cav_path,
        1400,
    );
    let p_cav = out_dir.join("buried_cavern_reverb.wav");
    write_pcm16_wav(&p_cav, &cav_buf, ACOUSTIC_SAMPLE_RATE).expect("write cavern wav");

    println!(
        "RESONANCE_LAB_WAV_PASS open_rms={:.4} (encl={:.2}) occ_rms={:.4} (tiles={}) cav_rms={:.4} (encl={:.2})",
        rms(&open_buf),
        open_path.enclosure,
        rms(&occ_buf),
        occ_path.occluded_tiles,
        rms(&cav_buf),
        cav_path.enclosure
    );
}
