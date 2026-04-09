//! Streaming Merkle frontier + ALR emission hooks.

use crate::alr::{Alr, PartialAlr, StreamStatus};
use crate::trace::{hash_event, merkle_parent, Hash, Phase, TraceEvent};
use crate::task::TaskId;

pub struct MerkleFrontier<const D: usize> {
    nodes: [Option<Hash>; D],
    size: u64,
}

impl<const D: usize> MerkleFrontier<D> {
    pub const fn new() -> Self {
        Self {
            nodes: [None; D],
            size: 0,
        }
    }

    pub fn append(&mut self, mut leaf: Hash) -> Hash {
        let mut level = 0usize;
        let mut size = self.size;

        while (size & 1) == 1 {
            if level >= D {
                break;
            }
            if let Some(left) = self.nodes[level] {
                leaf = merkle_parent(left, leaf);
                self.nodes[level] = None;
            }
            size >>= 1;
            level = level.saturating_add(1);
        }

        if level < D {
            self.nodes[level] = Some(leaf);
            self.size = self.size.saturating_add(1);
        }

        self.root()
    }

    pub fn root(&self) -> Hash {
        let mut acc: Option<Hash> = None;
        for node in self.nodes.iter() {
            if let Some(hash) = node {
                acc = Some(match acc {
                    None => *hash,
                    Some(prev) => merkle_parent(*hash, prev),
                });
            }
        }
        acc.unwrap_or([0u8; 32])
    }

    pub fn size(&self) -> u64 {
        self.size
    }
}

pub struct StreamRecorder<const D: usize> {
    root: TaskId,
    prev: Hash,
    frontier: MerkleFrontier<D>,
    count: u64,
}

impl<const D: usize> StreamRecorder<D> {
    pub const fn new(root: TaskId) -> Self {
        Self {
            root,
            prev: [0u8; 32],
            frontier: MerkleFrontier::new(),
            count: 0,
        }
    }

    pub fn record(&mut self, event: &TraceEvent) -> Hash {
        let leaf = hash_event(self.prev, event);
        self.prev = leaf;
        self.count = self.count.saturating_add(1);
        self.frontier.append(leaf)
    }

    pub fn root(&self) -> Hash {
        self.frontier.root()
    }

    pub fn event_count(&self) -> u64 {
        self.count
    }

    pub fn root_task(&self) -> TaskId {
        self.root
    }

    pub fn final_hash(&self) -> Hash {
        self.prev
    }
}

#[derive(Clone, Copy)]
pub struct StreamPolicy {
    pub emit_every: u64,
    pub emit_on_cancel: bool,
    pub emit_on_complete: bool,
}

impl StreamPolicy {
    pub const fn disabled() -> Self {
        Self {
            emit_every: 0,
            emit_on_cancel: false,
            emit_on_complete: false,
        }
    }

    pub const fn realtime() -> Self {
        Self {
            emit_every: 1,
            emit_on_cancel: true,
            emit_on_complete: true,
        }
    }
}

pub fn should_emit(policy: &StreamPolicy, count: u64, phase: Phase) -> bool {
    if policy.emit_every > 0 && count % policy.emit_every == 0 {
        return true;
    }
    if policy.emit_on_cancel && phase == Phase::Cancel {
        return true;
    }
    if policy.emit_on_complete && phase == Phase::Complete {
        return true;
    }
    false
}

pub fn status_for_phase(phase: Phase) -> StreamStatus {
    if phase == Phase::Cancel {
        StreamStatus::Partial
    } else {
        StreamStatus::Running
    }
}

pub trait AlrEmitter {
    fn emit_partial(&mut self, alr: &PartialAlr);
    fn emit_final(&mut self, alr: &Alr);
}

pub struct NoopAlrEmitter;

impl AlrEmitter for NoopAlrEmitter {
    fn emit_partial(&mut self, _alr: &PartialAlr) {}

    fn emit_final(&mut self, _alr: &Alr) {}
}
