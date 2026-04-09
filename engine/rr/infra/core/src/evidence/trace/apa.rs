extern crate alloc;

use alloc::vec::Vec;

use super::ze::ZeProof;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApaOutcome {
    ChainComplete,
    Aborted(u32),
    Rejected(u32),
    Success,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApaRecord {
    pub trace_id: u64,
    pub stage_flag: u32,
    pub final_hash: u32,
    pub hook_count: u16,
    pub outcome: ApaOutcome,
    pub signature: Option<[u8; 64]>,
}

pub fn from_ze(proof: &ZeProof, outcome: ApaOutcome) -> ApaRecord {
    ApaRecord {
        trace_id: proof.trace_id,
        stage_flag: proof.stage_flag,
        final_hash: proof.final_hash,
        hook_count: proof.steps.len() as u16,
        outcome,
        signature: None,
    }
}

pub const RING_SIZE: usize = 256;

#[derive(Debug, Clone)]
pub struct ApaRing {
    records: Vec<ApaRecord>, // bounded by RING_SIZE
}

impl Default for ApaRing {
    fn default() -> Self {
        Self::new()
    }
}

impl ApaRing {
    pub fn new() -> Self {
        Self {
            records: Vec::new(),
        }
    }

    pub fn emit(&mut self, record: ApaRecord) {
        if self.records.len() >= RING_SIZE {
            self.records.remove(0);
        }
        self.records.push(record);
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn flush_all(&mut self) -> Vec<ApaRecord> {
        core::mem::take(&mut self.records)
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}
