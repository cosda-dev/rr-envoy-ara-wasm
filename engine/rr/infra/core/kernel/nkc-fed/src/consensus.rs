use alloc::vec::Vec;

use crate::types::{GlobalDecision, GlobalResult, NodeDecision, NodeVerdict};

pub trait FederatedConsensus {
    fn submit(&mut self, verdict: NodeVerdict);
    fn finalize(&self) -> GlobalResult;
    fn reset(&mut self);
}

#[derive(Clone, Debug)]
pub struct WeightedFederatedConsensus {
    threshold: u32,
    verdicts: Vec<NodeVerdict>,
}

impl WeightedFederatedConsensus {
    pub fn new(threshold: u32) -> Self {
        Self {
            threshold,
            verdicts: Vec::new(),
        }
    }

    pub fn threshold(&self) -> u32 {
        self.threshold
    }

    pub fn verdicts(&self) -> &[NodeVerdict] {
        &self.verdicts
    }
}

impl FederatedConsensus for WeightedFederatedConsensus {
    fn submit(&mut self, verdict: NodeVerdict) {
        if let Some(existing) = self
            .verdicts
            .iter_mut()
            .find(|item| item.node_id == verdict.node_id)
        {
            *existing = verdict;
        } else {
            self.verdicts.push(verdict);
        }
    }

    fn finalize(&self) -> GlobalResult {
        let mut approve_weight = 0u32;
        let mut reject_weight = 0u32;
        let mut defer_weight = 0u32;

        for verdict in &self.verdicts {
            match verdict.decision {
                NodeDecision::Approve => {
                    approve_weight = approve_weight.saturating_add(verdict.weight)
                }
                NodeDecision::Reject => {
                    reject_weight = reject_weight.saturating_add(verdict.weight)
                }
                NodeDecision::Defer => defer_weight = defer_weight.saturating_add(verdict.weight),
            }
        }

        let decision = if reject_weight > 0 && approve_weight > 0 {
            GlobalDecision::Conflict
        } else if approve_weight >= self.threshold {
            GlobalDecision::Approve
        } else if reject_weight >= self.threshold {
            GlobalDecision::Reject
        } else {
            GlobalDecision::Conflict
        };

        GlobalResult {
            decision,
            approve_weight,
            reject_weight,
            defer_weight,
            total_weight: approve_weight
                .saturating_add(reject_weight)
                .saturating_add(defer_weight),
            threshold: self.threshold,
            participants: self.verdicts.len() as u32,
        }
    }

    fn reset(&mut self) {
        self.verdicts.clear();
    }
}
