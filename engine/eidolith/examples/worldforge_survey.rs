//! Headless survey of two independently streamed worlds.
use eidolith::chunk::Viewport;
use eidolith::genesis::{Matter, Size};
use eidolith::worldforge::{Deposit, WorldKey, WorldSession};

fn main() {
    let mut args = std::env::args().skip(1);
    let seed = args
        .next()
        .map(|s| s.parse::<i64>().expect("pass a signed integer seed"))
        .unwrap_or(82);
    let other = args
        .next()
        .map(|s| s.parse::<i64>().expect("pass a signed integer seed"))
        .unwrap_or(-17);
    for (slot, seed) in [(1, seed), (2, other)] {
        let key = WorldKey::choose([slot; 16], Size::Tiny, Some(seed), || unreachable!());
        let mut session = WorldSession::new(key, 3, 64).unwrap();
        let (width, height) = key.size.dimensions();
        let mut peaks = 0;
        let mut deposits = [0u64; 3];
        let mut waters = 0;
        for left in (-width / 2..width / 2).step_by(32) {
            for top in (0..height).step_by(32) {
                let view = Viewport {
                    left,
                    right: left + 31,
                    top,
                    bottom: top + 31,
                };
                assert_eq!(session.advance(view, 1), Some(true));
                peaks = peaks.max(session.resident_chunks());
                for y in top..top + 32 {
                    for x in left..left + 32 {
                        let s = session.sample(x, y).unwrap();
                        match s.deposit {
                            Some(Deposit::RootAmber) => deposits[0] += 1,
                            Some(Deposit::PrismQuartz) => deposits[1] += 1,
                            Some(Deposit::BasaltIron) => deposits[2] += 1,
                            None => {}
                        }
                        waters += u64::from(s.cell.matter == Matter::Water);
                    }
                }
            }
        }
        let y = session.surface(0).unwrap();
        let spawn = Viewport { left: 0, right: 0, top: y, bottom: y };
        assert_eq!(session.advance(spawn, 1), Some(true));
        session.edit(0, y, Matter::Air).unwrap();
        let save = session.snapshot();
        let mut reopened = WorldSession::reopen(key, 3, 64, &save).unwrap();
        assert_eq!(reopened.advance(spawn, 1), Some(true));
        assert_eq!(reopened.sample(0, y).unwrap().cell.matter, Matter::Air);
        println!(
            "slot={slot} seed={seed} size={width}x{height} resident_peak={peaks} water={waters} deposits={deposits:?} edit_reopened=true"
        );
    }
}
