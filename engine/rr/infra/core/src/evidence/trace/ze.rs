extern crate alloc;

use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZeStep {
    pub hook_id: u64,
    pub input_hash: u32,
    pub output_hash: u32,
    pub result_tag: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZeProof {
    pub trace_id: u64,
    pub steps: Vec<ZeStep>,
    pub final_hash: u32,
    pub stage_flag: u32,
}

impl ZeProof {
    pub fn new(trace_id: u64, stage_flag: u32) -> Self {
        Self {
            trace_id,
            steps: Vec::new(),
            final_hash: 0,
            stage_flag,
        }
    }

    pub fn push_step(&mut self, step: ZeStep) {
        let mut h = self.final_hash;
        h = chain_hash(h, step.hook_id as u32);
        h = chain_hash(h, step.input_hash);
        h = chain_hash(h, step.output_hash);
        h = chain_hash(h, step.result_tag as u32);
        self.final_hash = h;
        self.steps.push(step);
    }

    pub fn finalize(&self) -> u32 {
        self.final_hash
    }
}

#[inline]
pub fn chain_hash(h: u32, v: u32) -> u32 {
    h.wrapping_mul(33).wrapping_add(v)
}

pub fn hash_bytes(data: &[u8]) -> u32 {
    let mut h: u32 = 5381;
    for &b in data {
        h = chain_hash(h, b as u32);
    }
    h
}
