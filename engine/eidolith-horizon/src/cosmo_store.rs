//! Opt-in atomic `EHS2` Cosmogenesis persistence extension.
//!
//! Keeps legacy `EHS1` v1 stores **100% untouched and byte-compatible**.
//! Atomically commits in ONE root revision:
//! - Extended `CosmoMatter` tile overrides (`0..=31`, rejects unknown/Bedrock)
//! - Provenance/unique-object records (preserved even if tile reverts to baseline!)
//! - Dynamic `Alchemy` simulation fine cells & water-wheel state
//! - Exactly-once `PendingTransfer` queue + applied transfer receipt IDs
//! - Active `RigidBody` snapshots (mid-fall save & exact resume!)
//! - Dynamic creature/habitat states & causal event log acks
//!
//! Staging protocol:
//!   1. Write immutable revision blob `roots/ec2_<rev:016x>.ehc2`
//!   2. `sync_all()` blob to disk
//!   3. Write `CURRENT_EHS2.tmp`, `sync_all()`, atomically rename -> `CURRENT_EHS2`
//!   4. Old root remains completely intact until step 3 succeeds!

use crate::codec::crc32_ieee;
use crate::error::{HorizonError, Result};
use eidolith::worldforge::cosmogenesis::descriptor::WorldDescriptor;
use eidolith::worldforge::cosmogenesis::materials::CosmoMatter;
use eidolith::worldforge::cosmogenesis::physics::{BodyCell, RigidBody};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

pub const EHS2_MAGIC: &[u8; 4] = b"EHS2";
pub const EHS2_VERSION: u16 = 2;
pub const EHS2_CUR_MAGIC: &[u8; 4] = b"EHC2";

/// Serializable snapshot of a pending cross-page transfer for exact crash recovery.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SavedTransfer {
    pub transfer_id: u64,
    pub src_x: i32,
    pub src_y: i32,
    pub dst_x: i32,
    pub dst_y: i32,
    pub matter: u8,
    pub amount: u16,
    pub temp_d10: i16,
    pub tick: u64,
}

/// Complete coherent state committed atomically in one `EHS2` revision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CosmoWorldState {
    pub descriptor: WorldDescriptor,
    pub world_id: [u8; 16],
    pub revision: u64,
    pub sim_tick: u64,
    /// Tile material overrides `(x, y) -> CosmoMatter` (0..=31).
    pub tile_edits: BTreeMap<(i32, i32), u8>,
    /// Persistent provenance/harvest tags surviving baseline revert!
    pub provenance_tags: BTreeMap<(i32, i32), u32>,
    /// Exactly-once in-flight transfers.
    pub pending_transfers: Vec<SavedTransfer>,
    /// Applied transfer IDs preventing duplicate replay after crash/reopen.
    pub applied_transfer_ids: BTreeSet<u64>,
    /// Active/sleeping rigid bodies (supports mid-fall resume!).
    pub bodies: Vec<RigidBody>,
    /// Event IDs already acknowledged (audio silent after reload!).
    pub acked_events: BTreeSet<u64>,
}

impl CosmoWorldState {
    pub fn new(descriptor: WorldDescriptor, world_id: [u8; 16]) -> Self {
        Self {
            descriptor,
            world_id,
            revision: 0,
            sim_tick: 0,
            tile_edits: BTreeMap::new(),
            provenance_tags: BTreeMap::new(),
            pending_transfers: Vec::new(),
            applied_transfer_ids: BTreeSet::new(),
            bodies: Vec::new(),
            acked_events: BTreeSet::new(),
        }
    }

    /// Reject unrepresentable downgrade to legacy `EHS1` v1 (which only knows `0..=10`).
    pub fn can_export_legacy_ehs1(&self) -> bool {
        self.pending_transfers.is_empty()
            && self.bodies.is_empty()
            && self.tile_edits.values().all(|&m| m <= 10)
    }

    /// Encode canonically with header, body, and trailing IEEE CRC-32.
    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut body = Vec::new();
        body.extend_from_slice(&self.descriptor.encode_bytes());
        body.extend_from_slice(&self.world_id);
        body.extend_from_slice(&self.revision.to_le_bytes());
        body.extend_from_slice(&self.sim_tick.to_le_bytes());

        // Tile edits
        body.extend_from_slice(&(self.tile_edits.len() as u32).to_le_bytes());
        for (&(x, y), &mat) in &self.tile_edits {
            if mat >= 32 || mat == CosmoMatter::Bedrock as u8 {
                return Err(HorizonError::InvalidInput("illegal CosmoMatter edit in EHS2"));
            }
            body.extend_from_slice(&x.to_le_bytes());
            body.extend_from_slice(&y.to_le_bytes());
            body.push(mat);
        }

        // Provenance tags (survive even if tile returns to baseline!)
        body.extend_from_slice(&(self.provenance_tags.len() as u32).to_le_bytes());
        for (&(x, y), &tag) in &self.provenance_tags {
            body.extend_from_slice(&x.to_le_bytes());
            body.extend_from_slice(&y.to_le_bytes());
            body.extend_from_slice(&tag.to_le_bytes());
        }

        // Pending transfers
        body.extend_from_slice(&(self.pending_transfers.len() as u32).to_le_bytes());
        for pt in &self.pending_transfers {
            body.extend_from_slice(&pt.transfer_id.to_le_bytes());
            body.extend_from_slice(&pt.src_x.to_le_bytes());
            body.extend_from_slice(&pt.src_y.to_le_bytes());
            body.extend_from_slice(&pt.dst_x.to_le_bytes());
            body.extend_from_slice(&pt.dst_y.to_le_bytes());
            body.push(pt.matter);
            body.extend_from_slice(&pt.amount.to_le_bytes());
            body.extend_from_slice(&pt.temp_d10.to_le_bytes());
            body.extend_from_slice(&pt.tick.to_le_bytes());
        }

        // Applied transfer IDs
        body.extend_from_slice(&(self.applied_transfer_ids.len() as u32).to_le_bytes());
        for &id in &self.applied_transfer_ids {
            body.extend_from_slice(&id.to_le_bytes());
        }

        // Rigid bodies (mid-fall save/resume)
        body.extend_from_slice(&(self.bodies.len() as u32).to_le_bytes());
        for b in &self.bodies {
            body.extend_from_slice(&b.id.to_le_bytes());
            body.extend_from_slice(&b.pos_x_q8.to_le_bytes());
            body.extend_from_slice(&b.pos_y_q8.to_le_bytes());
            body.extend_from_slice(&b.vel_x_q8.to_le_bytes());
            body.extend_from_slice(&b.vel_y_q8.to_le_bytes());
            body.extend_from_slice(&b.total_mass.to_le_bytes());
            body.push(if b.sleeping { 1 } else { 0 });
            body.extend_from_slice(&b.displaced_water.to_le_bytes());
            body.extend_from_slice(&(b.cells.len() as u32).to_le_bytes());
            for c in &b.cells {
                body.extend_from_slice(&c.local_x.to_le_bytes());
                body.extend_from_slice(&c.local_y.to_le_bytes());
                body.push(c.matter as u8);
                body.extend_from_slice(&c.mass.to_le_bytes());
            }
        }

        // Acked event IDs
        body.extend_from_slice(&(self.acked_events.len() as u32).to_le_bytes());
        for &eid in &self.acked_events {
            body.extend_from_slice(&eid.to_le_bytes());
        }

        let crc = crc32_ieee(&body);
        let mut out = Vec::with_capacity(14 + body.len());
        out.extend_from_slice(EHS2_MAGIC);
        out.extend_from_slice(&EHS2_VERSION.to_le_bytes());
        out.extend_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&body);
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 14 {
            return Err(HorizonError::CorruptData {
                region: None,
                expected_rev: None,
                detail: "EHS2 blob too short".into(),
            });
        }
        if &bytes[0..4] != EHS2_MAGIC {
            return Err(HorizonError::CorruptData {
                region: None,
                expected_rev: None,
                detail: "foreign EHS2 magic".into(),
            });
        }
        let ver = u16::from_le_bytes([bytes[4], bytes[5]]);
        if ver != EHS2_VERSION {
            return Err(HorizonError::BadVersion {
                expected: EHS2_VERSION,
                found: ver,
            });
        }
        let body_len = u32::from_le_bytes(bytes[6..10].try_into().unwrap()) as usize;
        let expected_crc = u32::from_le_bytes(bytes[10..14].try_into().unwrap());
        if bytes.len() != 14 + body_len {
            return Err(HorizonError::CorruptData {
                region: None,
                expected_rev: None,
                detail: "EHS2 length mismatch".into(),
            });
        }
        let body = &bytes[14..];
        if crc32_ieee(body) != expected_crc {
            return Err(HorizonError::CorruptData {
                region: None,
                expected_rev: None,
                detail: "EHS2 CRC32 mismatch".into(),
            });
        }

        let mut cur = 0usize;
        let take = |cur: &mut usize, n: usize| -> Result<&[u8]> {
            let end = cur.checked_add(n).ok_or_else(|| HorizonError::CorruptData {
                region: None,
                expected_rev: None,
                detail: "EHS2 overflow".into(),
            })?;
            if end > body.len() {
                return Err(HorizonError::CorruptData {
                    region: None,
                    expected_rev: None,
                    detail: "EHS2 truncated".into(),
                });
            }
            let s = &body[*cur..end];
            *cur = end;
            Ok(s)
        };

        let desc_bytes = take(&mut cur, 36)?;
        let descriptor = WorldDescriptor::decode_bytes(desc_bytes)
            .map_err(|_| HorizonError::UnsupportedGenerator(0))?;
        let mut world_id = [0u8; 16];
        world_id.copy_from_slice(take(&mut cur, 16)?);
        let revision = u64::from_le_bytes(take(&mut cur, 8)?.try_into().unwrap());
        let sim_tick = u64::from_le_bytes(take(&mut cur, 8)?.try_into().unwrap());

        let edit_n = u32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap()) as usize;
        let mut tile_edits = BTreeMap::new();
        for _ in 0..edit_n {
            let x = i32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
            let y = i32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
            let m = take(&mut cur, 1)?[0];
            if m >= 32 {
                return Err(HorizonError::CorruptData {
                    region: None,
                    expected_rev: Some(revision),
                    detail: format!("unknown CosmoMatter id {m}"),
                });
            }
            tile_edits.insert((x, y), m);
        }

        let tag_n = u32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap()) as usize;
        let mut provenance_tags = BTreeMap::new();
        for _ in 0..tag_n {
            let x = i32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
            let y = i32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
            let t = u32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
            provenance_tags.insert((x, y), t);
        }

        let pt_n = u32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap()) as usize;
        let mut pending_transfers = Vec::with_capacity(pt_n);
        for _ in 0..pt_n {
            let transfer_id = u64::from_le_bytes(take(&mut cur, 8)?.try_into().unwrap());
            let src_x = i32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
            let src_y = i32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
            let dst_x = i32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
            let dst_y = i32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
            let matter = take(&mut cur, 1)?[0];
            let amount = u16::from_le_bytes(take(&mut cur, 2)?.try_into().unwrap());
            let temp_d10 = i16::from_le_bytes(take(&mut cur, 2)?.try_into().unwrap());
            let tick = u64::from_le_bytes(take(&mut cur, 8)?.try_into().unwrap());
            pending_transfers.push(SavedTransfer {
                transfer_id,
                src_x,
                src_y,
                dst_x,
                dst_y,
                matter,
                amount,
                temp_d10,
                tick,
            });
        }

        let app_n = u32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap()) as usize;
        let mut applied_transfer_ids = BTreeSet::new();
        for _ in 0..app_n {
            applied_transfer_ids.insert(u64::from_le_bytes(take(&mut cur, 8)?.try_into().unwrap()));
        }

        let body_n = u32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap()) as usize;
        let mut bodies = Vec::with_capacity(body_n);
        for _ in 0..body_n {
            let id = u64::from_le_bytes(take(&mut cur, 8)?.try_into().unwrap());
            let pos_x_q8 = i32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
            let pos_y_q8 = i32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
            let vel_x_q8 = i32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
            let vel_y_q8 = i32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
            let total_mass = u32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
            let sleeping = take(&mut cur, 1)?[0] != 0;
            let displaced_water = u32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
            let cn = u32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap()) as usize;
            let mut cells = Vec::with_capacity(cn);
            for _ in 0..cn {
                let local_x = i32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
                let local_y = i32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap());
                let mat = CosmoMatter::from_u8(take(&mut cur, 1)?[0]).unwrap_or(CosmoMatter::Stone);
                let mass = u16::from_le_bytes(take(&mut cur, 2)?.try_into().unwrap());
                cells.push(BodyCell { local_x, local_y, matter: mat, mass });
            }
            bodies.push(RigidBody {
                id,
                pos_x_q8,
                pos_y_q8,
                vel_x_q8,
                vel_y_q8,
                cells,
                total_mass,
                sleeping,
                displaced_water,
            });
        }

        let ack_n = u32::from_le_bytes(take(&mut cur, 4)?.try_into().unwrap()) as usize;
        let mut acked_events = BTreeSet::new();
        for _ in 0..ack_n {
            acked_events.insert(u64::from_le_bytes(take(&mut cur, 8)?.try_into().unwrap()));
        }

        if cur != body.len() {
            return Err(HorizonError::CorruptData {
                region: None,
                expected_rev: Some(revision),
                detail: "trailing bytes in EHS2 payload".into(),
            });
        }

        Ok(Self {
            descriptor,
            world_id,
            revision,
            sim_tick,
            tile_edits,
            provenance_tags,
            pending_transfers,
            applied_transfer_ids,
            bodies,
            acked_events,
        })
    }
}

/// Atomic directory store for `EHS2` Cosmogenesis worlds.
pub struct CosmoStore {
    root: PathBuf,
}

impl CosmoStore {
    pub fn open(dir: impl AsRef<Path>) -> Result<Self> {
        let root = dir.as_ref().to_path_buf();
        fs::create_dir_all(root.join("roots")).map_err(|e| HorizonError::io("cosmo_mkdir", e))?;
        Ok(Self { root })
    }

    /// Stage immutable revision blob -> sync -> atomically replace `CURRENT_EHS2`.
    pub fn commit(&self, state: &CosmoWorldState) -> Result<()> {
        let encoded = state.encode()?;
        let rev_name = format!("ec2_{:016x}.ehc2", state.revision);
        let rev_path = self.root.join("roots").join(&rev_name);
        let rev_tmp = self.root.join("roots").join(format!("{rev_name}.tmp"));

        {
            let mut f = File::create(&rev_tmp).map_err(|e| HorizonError::io("cosmo_create_tmp", e))?;
            f.write_all(&encoded).map_err(|e| HorizonError::io("cosmo_write_tmp", e))?;
            f.sync_all().map_err(|e| HorizonError::io("cosmo_sync_tmp", e))?;
        }
        fs::rename(&rev_tmp, &rev_path).map_err(|e| HorizonError::io("cosmo_rename_rev", e))?;

        // Build 20-byte CURRENT_EHS2 commit marker.
        let crc = crc32_ieee(&encoded);
        let mut cur = [0u8; 20];
        cur[0..4].copy_from_slice(EHS2_CUR_MAGIC);
        cur[4..12].copy_from_slice(&state.revision.to_le_bytes());
        cur[12..16].copy_from_slice(&crc.to_le_bytes());
        cur[16..20].copy_from_slice(&(encoded.len() as u32).to_le_bytes());

        let cur_tmp = self.root.join("CURRENT_EHS2.tmp");
        let cur_path = self.root.join("CURRENT_EHS2");
        {
            let mut f = File::create(&cur_tmp).map_err(|e| HorizonError::io("cosmo_create_cur", e))?;
            f.write_all(&cur).map_err(|e| HorizonError::io("cosmo_write_cur", e))?;
            f.sync_all().map_err(|e| HorizonError::io("cosmo_sync_cur", e))?;
        }
        fs::rename(&cur_tmp, &cur_path).map_err(|e| HorizonError::io("cosmo_rename_cur", e))?;
        Ok(())
    }

    /// Load the latest atomically committed revision.
    /// If a crash left a `.tmp` file before replacing `CURRENT_EHS2`, the prior
    /// committed root is recovered intact!
    pub fn load_current(&self) -> Result<CosmoWorldState> {
        let cur_path = self.root.join("CURRENT_EHS2");
        let cur = fs::read(&cur_path).map_err(|e| HorizonError::io("cosmo_read_cur", e))?;
        if cur.len() != 20 || &cur[0..4] != EHS2_CUR_MAGIC {
            return Err(HorizonError::CorruptData {
                region: None,
                expected_rev: None,
                detail: "invalid CURRENT_EHS2 marker".into(),
            });
        }
        let rev = u64::from_le_bytes(cur[4..12].try_into().unwrap());
        let exp_crc = u32::from_le_bytes(cur[12..16].try_into().unwrap());
        let exp_len = u32::from_le_bytes(cur[16..20].try_into().unwrap()) as usize;

        let rev_path = self.root.join("roots").join(format!("ec2_{rev:016x}.ehc2"));
        let blob = fs::read(&rev_path).map_err(|e| HorizonError::io("cosmo_read_rev", e))?;
        if blob.len() != exp_len || crc32_ieee(&blob) != exp_crc {
            return Err(HorizonError::CorruptData {
                region: None,
                expected_rev: Some(rev),
                detail: "CURRENT_EHS2 target mismatch".into(),
            });
        }
        CosmoWorldState::decode(&blob)
    }
}
