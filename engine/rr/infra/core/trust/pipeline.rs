use alloc::string::String;
use alloc::vec::Vec;

use crate::acm::{AcmContext, AscResult};
use crate::time::ClockSnapshot;
use crate::trust_graph::TrustEngine;

pub trait AscInput {
    fn actor_id(&self) -> &str;
}

pub fn build_acm_context<I, F>(
    proposal_id: String,
    asc_inputs: &[I],
    evaluator: &mut F,
    trust: &TrustEngine,
    now: ClockSnapshot,
    quorum: f32,
) -> AcmContext
where
    I: AscInput,
    F: FnMut(&I, f32) -> AscResult,
{
    let mut results: Vec<AscResult> = Vec::with_capacity(asc_inputs.len());

    for input in asc_inputs.iter() {
        let weight = trust.asc_weight(input.actor_id(), &now);
        results.push(evaluator(input, weight));
    }

    AcmContext::from_asc_results(proposal_id, results, quorum)
}
