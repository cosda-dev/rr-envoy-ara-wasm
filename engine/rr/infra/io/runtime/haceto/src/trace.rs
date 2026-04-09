//! Trace events + Merkle trace tree (deterministic, audit-grade).

use heapless::{Vec};

use crate::cancel_graph::CancelReason;
use crate::task::TaskId;

pub type Hash = [u8; 32];

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Spawn = 0,
    Start = 1,
    Yield = 2,
    Complete = 3,
    Cancel = 4,
}

#[derive(Debug, Clone, Copy)]
pub struct TraceEvent {
    pub task_id: TaskId,
    pub parent_id: Option<TaskId>,
    pub phase: Phase,
    pub ts: u64,
    pub causality_hash: Hash,
    pub input_hash: Hash,
    pub output_hash: Hash,
    pub cancel_reason: Option<CancelReason>,
}

pub struct TraceChain {
    pub root_task: TaskId,
    pub final_hash: Hash,
    pub event_count: u64,
}

pub struct TraceRecorder<const N: usize> {
    root: TaskId,
    prev: Hash,
    leaves: Vec<Hash, N>,
    count: u64,
}

impl<const N: usize> TraceRecorder<N> {
    pub fn new(root: TaskId) -> Self {
        Self {
            root,
            prev: [0u8; 32],
            leaves: Vec::new(),
            count: 0,
        }
    }

    pub fn record(&mut self, event: &TraceEvent) -> Option<Hash> {
        let hash = hash_event(self.prev, event);
        self.prev = hash;
        if self.leaves.push(hash).is_err() {
            return None;
        }
        self.count = self.count.saturating_add(1);
        Some(hash)
    }

    pub fn chain(&self) -> TraceChain {
        TraceChain {
            root_task: self.root,
            final_hash: self.prev,
            event_count: self.count,
        }
    }

    pub fn merkle(&self) -> MerkleTrace<N> {
        build_merkle(&self.leaves)
    }
}

pub struct MerkleTrace<const N: usize> {
    pub levels: Vec<Vec<Hash, N>, 32>,
    pub leaf_count: usize,
}

pub struct MerkleProof<const D: usize> {
    pub leaf: Hash,
    pub path: Vec<(Hash, bool), D>,
}

pub fn build_merkle<const N: usize>(leaves: &Vec<Hash, N>) -> MerkleTrace<N> {
    let mut levels: Vec<Vec<Hash, N>, 32> = Vec::new();
    let _ = levels.push(leaves.clone());
    let mut current = leaves.clone();

    while current.len() > 1 {
        let mut next: Vec<Hash, N> = Vec::new();
        let mut i = 0;
        while i < current.len() {
            let left = current[i];
            let right = if i + 1 < current.len() { current[i + 1] } else { left };
            let _ = next.push(merkle_parent(left, right));
            i += 2;
        }
        let _ = levels.push(next.clone());
        current = next;
    }

    MerkleTrace {
        levels,
        leaf_count: leaves.len(),
    }
}

pub fn root<const N: usize>(tree: &MerkleTrace<N>) -> Hash {
    tree.levels
        .last()
        .and_then(|lvl| lvl.get(0))
        .copied()
        .unwrap_or([0u8; 32])
}

pub fn build_proof<const N: usize, const D: usize>(
    tree: &MerkleTrace<N>,
    index: usize,
) -> MerkleProof<D> {
    let mut path: Vec<(Hash, bool), D> = Vec::new();
    let mut idx = index;

    for level in tree.levels.iter() {
        if level.len() <= 1 {
            break;
        }
        let is_right = idx % 2 == 1;
        let sibling_idx = if is_right { idx - 1 } else { idx + 1 };
        let sibling = if sibling_idx < level.len() {
            level[sibling_idx]
        } else {
            level[idx]
        };
        let _ = path.push((sibling, is_right));
        idx /= 2;
    }

    MerkleProof {
        leaf: tree.levels[0][index],
        path,
    }
}

pub fn verify_proof<const D: usize>(root_hash: Hash, proof: &MerkleProof<D>) -> bool {
    let mut hash = proof.leaf;
    for (sibling, is_right) in proof.path.iter() {
        hash = if *is_right {
            merkle_parent(*sibling, hash)
        } else {
            merkle_parent(hash, *sibling)
        };
    }
    hash == root_hash
}

pub fn merkle_parent(left: Hash, right: Hash) -> Hash {
    hash_concat(&left, &right)
}

pub fn hash_event(prev: Hash, e: &TraceEvent) -> Hash {
    let mut h = Hasher::new();
    h.mix_bytes(&prev);
    h.mix_u64(e.task_id.0);
    h.mix_u64(e.parent_id.map(|v| v.0).unwrap_or(0));
    h.mix_u64(e.phase as u64);
    h.mix_u64(e.ts);
    h.mix_bytes(&e.causality_hash);
    h.mix_bytes(&e.input_hash);
    h.mix_bytes(&e.output_hash);
    h.mix_u64(e.cancel_reason.unwrap_or(CancelReason::None) as u64);
    h.finish()
}

pub fn hash_bytes(data: &[u8]) -> Hash {
    let mut h = Hasher::new();
    h.mix_bytes(data);
    h.finish()
}

fn hash_concat(a: &[u8; 32], b: &[u8; 32]) -> Hash {
    let mut h = Hasher::new();
    h.mix_bytes(a);
    h.mix_bytes(b);
    h.finish()
}

struct Hasher {
    state: u64,
}

impl Hasher {
    fn new() -> Self {
        Self { state: 0xcbf29ce484222325 }
    }

    fn mix_u64(&mut self, v: u64) {
        self.state ^= v;
        self.state = self
            .state
            .wrapping_mul(0x100000001b3)
            .wrapping_add(0x9e3779b97f4a7c15);
    }

    fn mix_bytes(&mut self, bytes: &[u8]) {
        let mut chunk = [0u8; 8];
        let mut i = 0;
        while i < bytes.len() {
            let remaining = bytes.len() - i;
            let take = if remaining >= 8 { 8 } else { remaining };
            chunk.fill(0);
            chunk[..take].copy_from_slice(&bytes[i..i + take]);
            self.mix_u64(u64::from_le_bytes(chunk));
            i += take;
        }
    }

    fn finish(&self) -> Hash {
        let mut out = [0u8; 32];
        let mut x = self.state;
        for idx in 0..4 {
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            let v = x.wrapping_mul(0x2545F4914F6CDD1D);
            out[idx * 8..idx * 8 + 8].copy_from_slice(&v.to_le_bytes());
        }
        out
    }
}
