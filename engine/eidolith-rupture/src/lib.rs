// SPDX-License-Identifier: Apache-2.0
use eidolith::genesis::Size;
use eidolith::infinitum_expedition::{
    observe_infinitum_expedition, ExpeditionObservation, ExpeditionPhase,
};
use eidolith::resonance_acoustics::ACOUSTIC_SAMPLE_RATE;
use eidolith::worldforge::cosmogenesis::materials::CosmoMatter;
use eidolith::worldforge::overdrive::AiGoal;

fn i(out: &mut Vec<u8>, v: i32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn goal_code(goal: AiGoal) -> i32 {
    match goal {
        AiGoal::Forage => 0,
        AiGoal::FleeToCover => 1,
        AiGoal::InvestigateNoise => 2,
        AiGoal::RerouteAroundStone => 3,
        AiGoal::DisperseSeed => 4,
        AiGoal::TelegraphAttack => 5,
        AiGoal::Recover => 6,
    }
}

fn frame(out: &mut Vec<u8>, view: ExpeditionObservation<'_>) {
    let phase = match view.phase {
        ExpeditionPhase::Survey => 0,
        ExpeditionPhase::Flow => 1,
        ExpeditionPhase::Structure => 2,
        ExpeditionPhase::Settled => 3,
    };
    let x = |wx: f32| ((wx - view.x0 as f32) * 100.0).round() as i32;
    let y = |wy: f32| ((wy - view.y0 as f32) * 100.0).round() as i32;
    for v in [
        phase,
        view.step as i32,
        view.plug.0 - view.x0,
        view.plug.1 - view.y0,
        view.water_initial as i32,
        view.water_remaining as i32,
        i32::from(view.link_fractured),
        x(view.bodies[0].x),
        y(view.bodies[0].y),
        x(view.bodies[1].x),
        y(view.bodies[1].y),
        x(view.grazer.x as f32 + 0.5),
        y(view.grazer.y as f32 + 0.5),
        goal_code(view.grazer.goal),
    ] {
        i(out, v);
    }
    for ly in 0..view.height {
        for lx in 0..view.width {
            let wx = view.x0 + lx as i32;
            let wy = view.y0 + ly as i32;
            let o = (ly * view.width + lx) * 3;
            let [r, g, b] = [
                view.lumen_rgb[o],
                view.lumen_rgb[o + 1],
                view.lumen_rgb[o + 2],
            ];
            let [r, g, b] = match view.solver.get_cell(wx, wy).matter {
                CosmoMatter::Water => [r / 4 + 12, g / 3 + 75, b / 4 + 135],
                CosmoMatter::Air
                    if phase > 0
                        && (wx - view.plug.0).abs() <= 1
                        && (view.plug.1..=view.plug.1 + 5).contains(&wy) =>
                {
                    [r / 5 + 13, g / 5 + 17, b / 5 + 26]
                }
                _ => [r, g, b],
            };
            i(
                out,
                (0xff00_0000 | (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)) as i32,
            );
        }
    }
}

/// RUP1: metadata, sampled engine frames, then signed 16-bit LE stereo at 48 kHz.
/// No rendering or simulation state escapes the invocation.
pub fn record(seed: i64, mode: i32) -> Option<Vec<u8>> {
    if !(0..=2).contains(&mode) || !(i64::from(i32::MIN)..=i64::from(i32::MAX)).contains(&seed) {
        return None;
    }
    let cut = mode == 2;
    let mut shots = Vec::new();
    let mut count = 0i32;
    let result = observe_infinitum_expedition(seed, Size::Tiny, cut, &mut |v| {
        if mode != 0 || v.phase == ExpeditionPhase::Survey {
            frame(&mut shots, v);
            count += 1;
        }
    })?;
    let snd: &[f32] = if mode == 0 { &[] } else { &result.stereo_audio };
    let mut out = Vec::with_capacity(40 + shots.len() + snd.len() * 2);
    out.extend_from_slice(b"RUP1");
    out.extend_from_slice(&result.seed.to_le_bytes());
    for v in [
        result.width as i32,
        result.height as i32,
        count,
        ACOUSTIC_SAMPLE_RATE as i32,
        snd.len() as i32,
        i32::from(result.lighting_parity_exact),
        result.ecology_biomass_after as i32,
    ] {
        i(&mut out, v);
    }
    out.extend_from_slice(&shots);
    for &s in snd {
        let q = if s.is_finite() {
            (s.clamp(-1.0, 1.0) * 32767.0).round() as i16
        } else {
            0
        };
        out.extend_from_slice(&q.to_le_bytes());
    }
    Some(out)
}

#[no_mangle]
pub extern "C" fn rupture_record(seed: i64, mode: i32) -> *mut Vec<u8> {
    record(seed, mode).map_or(std::ptr::null_mut(), |bytes| Box::into_raw(Box::new(bytes)))
}

/// # Safety
/// If non-null, handle must still be owned by the caller from rupture_record.
#[no_mangle]
pub unsafe extern "C" fn rupture_len(handle: *const Vec<u8>) -> usize {
    handle.as_ref().map_or(0, Vec::len)
}

/// # Safety
/// If non-null, handle must remain live until the caller has copied the buffer.
#[no_mangle]
pub unsafe extern "C" fn rupture_bytes(handle: *const Vec<u8>) -> *const u8 {
    handle.as_ref().map_or(std::ptr::null(), |v| v.as_ptr())
}

/// # Safety
/// Exactly one release is allowed for each successful rupture_record.
#[no_mangle]
pub unsafe extern "C" fn rupture_release(handle: *mut Vec<u8>) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn field(b: &[u8], off: usize) -> i32 {
        i32::from_le_bytes(b[off..off + 4].try_into().unwrap())
    }
    #[test]
    fn native_real_expedition_and_control() {
        let a = record(20261220, 1).unwrap();
        let b = record(20261220, 2).unwrap();
        let survey = record(20261220, 0).unwrap();
        assert_eq!(&b[..4], b"RUP1");
        assert_eq!(&a[4..12], &b[4..12]);
        assert_eq!(field(&b, 20), 17);
        assert_eq!(field(&survey, 20), 1);
        assert_eq!(field(&survey, 28), 0);
        let stride = 14 * 4 + 128 * 64 * 4;
        assert_eq!(&b[40..40 + stride], &survey[40..]);
        assert_eq!(&a[40..40 + stride], &survey[40..]);
        let e = 40 + 16 * stride;
        assert_eq!(field(&b, e), 3);
        assert_eq!(field(&b, e + 24), 1);
        assert_eq!(field(&a, e + 24), 0);
        assert!(field(&b, e + 20) < field(&b, e + 16));
        assert_eq!(field(&b, 32), 1);
        assert_eq!(b.len(), 40 + 17 * stride + 2 * field(&b, 28) as usize);
        assert_ne!(&a[40 + 17 * stride..], &b[40 + 17 * stride..]);
        assert_ne!(&record(41, 0).unwrap()[40..], &survey[40..]);
        assert!(record(20261220, -1).is_none());
    }
}
