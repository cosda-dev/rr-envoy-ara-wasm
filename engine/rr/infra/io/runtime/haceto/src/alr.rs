//! ALR proof structures (final + streaming snapshots).

use heapless::Vec;

use rr_infra_io_hasi::RouterContext;

use crate::root_chain::LedgerAnchor;
use crate::task::TaskId;
use crate::trace::{hash_bytes, Hash};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlrStatus {
    Accepted,
    Rejected,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamStatus {
    Running,
    Partial,
}

pub struct Alr {
    pub status: AlrStatus,
    pub output_hash: Hash,
    pub task_root: TaskId,
    pub context: RouterContext,
    pub trace_root: Hash,
    pub event_count: u64,
    pub ze_proof: ZeProof,
    pub asc_signatures: Vec<AscSignature, 8>,
    pub ledger_anchor: Option<LedgerAnchor>,
}

pub struct ZeProof {
    pub merkle_root: Hash,
    pub rc_frame_hash: Hash,
    pub dim_snapshot_hash: Hash,
    pub commitment: Hash,
}

pub struct ZESnapshot {
    pub root: Hash,
    pub event_count: u64,
    pub ts: u64,
    pub rc_hash: Hash,
    pub dim_hash: Hash,
    pub commitment: Hash,
}

pub struct PartialAlr {
    pub status: StreamStatus,
    pub snapshot: ZESnapshot,
    pub trace_root: Hash,
    pub event_count: u64,
    pub signature: Option<AscSignature>,
}

pub struct AscSignature {
    pub signer_aid: u64,
    pub weight: u32,
    pub sig: [u8; 64],
}

pub fn build_ze_proof_merkle(root: Hash, rc: Hash, dim: Hash) -> ZeProof {
    let mut buf = [0u8; 96];
    buf[..32].copy_from_slice(&root);
    buf[32..64].copy_from_slice(&rc);
    buf[64..].copy_from_slice(&dim);
    let commitment = hash_bytes(&buf);
    ZeProof {
        merkle_root: root,
        rc_frame_hash: rc,
        dim_snapshot_hash: dim,
        commitment,
    }
}

pub fn empty_proof(root: Hash, rc: Hash, dim: Hash) -> ZeProof {
    build_ze_proof_merkle(root, rc, dim)
}

pub fn build_snapshot(root: Hash, count: u64, ts: u64, rc: Hash, dim: Hash) -> ZESnapshot {
    let mut buf = [0u8; 112];
    buf[..32].copy_from_slice(&root);
    buf[32..64].copy_from_slice(&rc);
    buf[64..96].copy_from_slice(&dim);
    buf[96..104].copy_from_slice(&count.to_le_bytes());
    buf[104..112].copy_from_slice(&ts.to_le_bytes());
    let commitment = hash_bytes(&buf);
    ZESnapshot {
        root,
        event_count: count,
        ts,
        rc_hash: rc,
        dim_hash: dim,
        commitment,
    }
}
