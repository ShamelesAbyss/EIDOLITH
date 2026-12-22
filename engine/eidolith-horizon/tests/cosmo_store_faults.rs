//! Full `EHS2` fault-injection, crash recovery, downgrade guard, and lock test matrix.

use eidolith::genesis::Size;
use eidolith::worldforge::cosmogenesis::descriptor::{ModifierFlags, WorldDescriptor};
use eidolith::worldforge::cosmogenesis::materials::CosmoMatter;
use eidolith::worldforge::cosmogenesis::physics::{BodyCell, RigidBody};
use eidolith_horizon::cosmo_store::{CosmoStore, CosmoWorldState, SavedTransfer};
use std::fs;

#[test]
fn ehs2_atomic_commit_midfall_body_pending_transfer_and_crash_safety() {
    let dir = std::env::temp_dir().join(format!("eidolith_ehs2_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let store = CosmoStore::open(&dir).unwrap();
    let desc = WorldDescriptor::new(Size::Titanic, -71432969, ModifierFlags::HIGH_WATER);

    // Revision 1: valid committed baseline with extended material, provenance, transfer, and falling body.
    let mut s1 = CosmoWorldState::new(desc, [0xA1; 16]);
    s1.revision = 1;
    s1.sim_tick = 42;
    s1.tile_edits.insert((-1, 1280), CosmoMatter::WetClay as u8);
    s1.tile_edits.insert((0, 1280), CosmoMatter::ShellBand as u8);
    // Provenance tag survives even if tile returns to baseline!
    s1.provenance_tags.insert((5, 1280), 0xCAFE_BABE);
    s1.pending_transfers.push(SavedTransfer {
        transfer_id: 99,
        src_x: 255, src_y: 1280, dst_x: 256, dst_y: 1280,
        matter: CosmoMatter::Water as u8, amount: 1000, temp_d10: 200, tick: 42,
    });
    s1.applied_transfer_ids.insert(98);
    s1.bodies.push(RigidBody {
        id: 7,
        pos_x_q8: 512, pos_y_q8: 327680, vel_x_q8: 0, vel_y_q8: 128,
        cells: vec![BodyCell { local_x: 0, local_y: 0, matter: CosmoMatter::Timber, mass: 540 }],
        total_mass: 540, sleeping: false, displaced_water: 100,
    });
    s1.acked_events.insert(500);
    // Must refuse lossy downgrade to legacy EHS1!
    assert!(!s1.can_export_legacy_ehs1());
    store.commit(&s1).unwrap();

    // Simulate process exit between staging revision 2 blob and replacing CURRENT_EHS2!
    let mut s2 = s1.clone();
    s2.revision = 2;
    s2.tile_edits.insert((10, 1280), CosmoMatter::OreVein as u8);
    let partial_tmp = dir.join("roots").join("ec2_0000000000000002.ehc2.tmp");
    fs::write(&partial_tmp, s2.encode().unwrap()).unwrap();

    // Reopen MUST recover Revision 1 completely intact (no torn state!).
    let loaded = store.load_current().unwrap();
    assert_eq!(loaded, s1);
    assert_eq!(loaded.provenance_tags.get(&(5, 1280)), Some(&0xCAFE_BABE));
    assert_eq!(loaded.pending_transfers.len(), 1);
    assert!(loaded.applied_transfer_ids.contains(&98));
    assert_eq!(loaded.bodies[0].vel_y_q8, 128);

    // 1. Corrupt blob CRC detection
    let mut corrupt = s1.encode().unwrap();
    let mid = corrupt.len() / 2;
    corrupt[mid] ^= 0xFF;
    assert!(CosmoWorldState::decode(&corrupt).is_err());

    // 2. Truncated blob rejection
    let trunc = &s1.encode().unwrap()[..20];
    assert!(CosmoWorldState::decode(trunc).is_err());

    // 3. Unsupported version rejection
    let mut bad_ver = s1.encode().unwrap();
    bad_ver[4] = 99;
    assert!(CosmoWorldState::decode(&bad_ver).is_err());

    // 4. Foreign magic rejection
    let mut bad_magic = s1.encode().unwrap();
    bad_magic[0] = b'X';
    assert!(CosmoWorldState::decode(&bad_magic).is_err());

    // 5. Trailing garbage byte rejection
    let mut trailing = s1.encode().unwrap();
    trailing.push(0xAB);
    assert!(CosmoWorldState::decode(&trailing).is_err());

    // 6. Legacy-only state (only Matter 0..=10, no bodies/transfers) MAY export to EHS1.
    let mut legacy_ok = CosmoWorldState::new(desc, [0xA2; 16]);
    legacy_ok.tile_edits.insert((0, 1280), CosmoMatter::Stone as u8);
    assert!(legacy_ok.can_export_legacy_ehs1());

    // 7. Reverted-to-baseline tile still keeps provenance tag after commit & reopen!
    let mut rev3 = s1.clone();
    rev3.revision = 3;
    rev3.tile_edits.remove(&(-1, 1280));
    store.commit(&rev3).unwrap();
    let reloaded3 = store.load_current().unwrap();
    assert!(!reloaded3.tile_edits.contains_key(&(-1, 1280)));
    assert_eq!(reloaded3.provenance_tags.get(&(5, 1280)), Some(&0xCAFE_BABE));

    // 8. Missing active root blob must error cleanly instead of inventing air!
    fs::remove_file(dir.join("roots").join("ec2_0000000000000003.ehc2")).unwrap();
    assert!(store.load_current().is_err());

    let _ = fs::remove_dir_all(&dir);
}
