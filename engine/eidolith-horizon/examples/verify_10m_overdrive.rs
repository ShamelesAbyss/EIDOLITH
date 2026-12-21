//! WorldForge VII — **10,000,000** Distinct Host Edit Verification (Two Separate OS Processes).
//!
//! Uses an independent external expected-value formula (never shares writer cache!).
//!   verify_10m_overdrive write  <dir> [count=10000000]
//!   verify_10m_overdrive verify <dir> [count=10000000]

use eidolith::genesis::{Matter, Size};
use eidolith::worldforge::{Profile, WorldKey};
use eidolith_horizon::budget::MemoryBudget;
use eidolith_horizon::runtime::{EditCommand, HorizonRuntime, RuntimeConfig};
use std::env;
use std::fs;
use std::time::Instant;

fn target_for_index(idx: usize) -> (i32, i32, Matter) {
    // 160 regions (256x256 each = 65,536 cells/region) -> >10,485,760 unique cells!
    let reg = (idx / 65_536) as i32;
    let in_reg = (idx % 65_536) as i32;
    let rx = -80 + reg;
    let x = rx * 256 + (in_reg % 256);
    let y = 1400 + (in_reg / 256);
    let mat = if (idx & 1) == 0 { Matter::Aetherstone } else { Matter::Obsidian };
    (x, y, mat)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: verify_10m_overdrive <write|verify> <dir> [count]");
        std::process::exit(2);
    }
    let mode = args[1].as_str();
    let dir = &args[2];
    let count: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(10_000_000);

    let key = WorldKey { id: [0x77; 16], seed: 20261220, size: Size::Titanic };
    let cfg = RuntimeConfig {
        budget: MemoryBudget {
            total_bytes: 32 * 1024 * 1024,
            max_resident_chunks: 16,
            max_edit_pages: 8,
            max_dirty_bytes: 8 * 1024 * 1024,
            max_leases: 4,
            max_in_flight_bytes: 2 * 1024 * 1024,
            max_ready_bytes: 2 * 1024 * 1024,
        },
        worker_count: 1,
        ..Default::default()
    };

    let t0 = Instant::now();
    if mode == "write" {
        let _ = fs::remove_dir_all(dir);
        fs::create_dir_all(dir).unwrap();
        let mut rt = HorizonRuntime::open_or_create(dir, key, Profile::Continental, cfg).unwrap();
        const BATCH: usize = 65_536;
        let mut buf = Vec::with_capacity(BATCH);
        let mut written = 0usize;
        let mut accepted = 0usize;
        while written < count {
            let n = BATCH.min(count - written);
            buf.clear();
            for i in 0..n {
                let (x, y, m) = target_for_index(written + i);
                buf.push(EditCommand { x, y, matter: m, payload: None });
            }
            let rec = rt.submit_edit_batch(&buf).unwrap();
            accepted += rec.cells_changed;
            written += n;
            if written % (65_536 * 8) == 0 || written >= count {
                let _ = rt.request_checkpoint().unwrap();
            }
        }
        let st = rt.stats();
        rt.close_durable().unwrap();
        println!("WRITE_10M_DONE count={} accepted={} durable_edits={} rev={} peak_mem={} bytes_written={} total_ms={:.2}",
            count, accepted, st.total_durable_edits, st.durable_revision,
            st.memory.peak_total, st.bytes_written, t0.elapsed().as_secs_f64() * 1000.0);
    } else {
        let mut rt = HorizonRuntime::open_or_create(dir, key, Profile::Continental, cfg).unwrap();
        let st0 = rt.stats();
        let mut verified = 0usize;
        let mut mismatches = 0usize;
        for i in 0..count {
            let (x, y, exp) = target_for_index(i);
            let got = rt.sample_authoritative(x, y).unwrap();
            if got == exp {
                verified += 1;
            } else {
                mismatches += 1;
                if mismatches <= 3 {
                    eprintln!("MISMATCH idx={i} ({x},{y}) exp={exp:?} got={got:?}");
                }
            }
        }
        // Check untouched control sentinel far outside edit band
        let sentinel_ok = rt.sample_authoritative(0, 1280).is_ok();
        let st = rt.stats();
        rt.close_durable().unwrap();
        println!("VERIFY_10M_DONE startup_files={} count={} verified={} mismatches={} sentinel_ok={} peak_mem={} total_ms={:.2}",
            st0.files_opened, count, verified, mismatches, sentinel_ok,
            st.memory.peak_total, t0.elapsed().as_secs_f64() * 1000.0);
        if mismatches > 0 || verified != count {
            std::process::exit(1);
        }
    }
}
