//! End-to-end coupled Operation Infinitum expedition test.

use eidolith::genesis::Size;
use eidolith::infinitum_expedition::run_infinitum_expedition;
use eidolith::worldforge::overdrive::AiGoal;

#[test]
fn coupled_expedition_diverges_from_untouched_control_with_exact_lighting_parity() {
    let ctrl = run_infinitum_expedition(20261220, Size::Tiny, false);
    let cut = run_infinitum_expedition(20261220, Size::Tiny, true);

    assert!(ctrl.lighting_parity_exact, "control lighting parity");
    assert!(cut.lighting_parity_exact, "incremental breach lighting must match reference bit-for-bit");
    assert!(!ctrl.link_fractured && cut.link_fractured, "breach shockwave must fracture support link");
    assert_eq!(cut.grazer_goal, AiGoal::FleeToCover, "grazer must react to breach noise");
    assert_ne!(ctrl.grazer_goal, cut.grazer_goal);
    assert!(cut.ecology_biomass_after > 120);
    assert!(cut.stereo_audio.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    let rms: f32 = (cut.stereo_audio.iter().map(|s| s * s).sum::<f32>() / cut.stereo_audio.len() as f32).sqrt();
    assert!(rms > 0.005, "coupled audio mix must be audible, got rms={rms}");
    assert_ne!(ctrl.after_rgb, cut.after_rgb);
}
