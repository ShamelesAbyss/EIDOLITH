//! Usage: worldforge_render_snapshot SEED LEFT TOP WIDTH HEIGHT OUT.rgba-input
use eidolith::{
    chunk::{Viewport, MAX_RESIDENT},
    genesis::Size,
    worldforge::{render_snapshot::MAX_SIDE, Profile, WorldKey, WorldSession},
};
use std::{env, fs, path::Path};

fn main() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.len() != 6 {
        return Err("expected SEED LEFT TOP WIDTH HEIGHT OUT; world size is Medium".into());
    }
    let seed: i64 = args[0].parse().map_err(|_| "invalid seed")?;
    let left: i32 = args[1].parse().map_err(|_| "invalid left")?;
    let top: i32 = args[2].parse().map_err(|_| "invalid top")?;
    let width: usize = args[3].parse().map_err(|_| "invalid width")?;
    let height: usize = args[4].parse().map_err(|_| "invalid height")?;
    if !(1..=MAX_SIDE).contains(&width) || !(1..=MAX_SIDE).contains(&height) {
        return Err("snapshot dimensions out of range".into());
    }
    let view = Viewport {
        left,
        top,
        right: left.checked_add(width as i32 - 1).ok_or("x overflow")?,
        bottom: top.checked_add(height as i32 - 1).ok_or("y overflow")?,
    };
    let mut world = WorldSession::new_with_profile(
        WorldKey { id: [1; 16], seed, size: Size::Medium },
        MAX_RESIDENT,
        0,
        Profile::Continental,
    ).ok_or("session creation failed")?;
    if world.advance(view, MAX_RESIDENT) != Some(true) {
        return Err("requested viewport cannot be made resident".into());
    }
    let mut pixels = vec![0; width * height * 4];
    world.write_render_snapshot(view, &mut pixels).map_err(|err| format!("{err:?}"))?;
    fs::write(Path::new(&args[5]), pixels).map_err(|err| err.to_string())
}
