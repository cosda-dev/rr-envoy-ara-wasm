extern crate alloc;

use crate::hbus::chain::ChainTracer;
use crate::hbus::traits::HookExecutionMeta;

use super::ze::{ZeProof, ZeStep};

pub struct ZeChainTracer {
    proof: ZeProof,
    last_input_hash: u32,
}

impl ZeChainTracer {
    pub fn new(seed: u64, tick: u64) -> Self {
        Self {
            // Compatibility adapter: legacy ctor maps to canonical fields.
            proof: ZeProof::new(seed, tick as u32),
            last_input_hash: 0,
        }
    }

    pub fn into_proof(self) -> ZeProof {
        self.proof
    }
}

impl ChainTracer for ZeChainTracer {
    fn step_begin(&mut self, _meta: &HookExecutionMeta, input_hash: u32) {
        self.last_input_hash = input_hash;
    }

    fn step_commit(&mut self, meta: &HookExecutionMeta, output_hash: u32, result_tag: u8) {
        self.proof.push_step(ZeStep {
            hook_id: meta.hook_id,
            input_hash: self.last_input_hash,
            output_hash,
            result_tag,
        });
        self.last_input_hash = output_hash;
    }

    fn chain_abort(&mut self, meta: &HookExecutionMeta, code: u32) {
        self.proof.push_step(ZeStep {
            hook_id: meta.hook_id,
            input_hash: self.last_input_hash,
            output_hash: code,
            result_tag: 3,
        });
    }

    fn chain_done(&mut self, final_hash: u32) {
        self.proof.final_hash = final_hash;
    }
}
