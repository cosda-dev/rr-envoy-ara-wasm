use crate::types::{GlobalDecision, GlobalResult, NodeVerdict};

pub trait ConflictResolver {
    fn resolve(
        &self,
        results: &[NodeVerdict],
        consensus: &GlobalResult,
        invalid_proofs: usize,
    ) -> GlobalDecision;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultConflictResolver;

impl ConflictResolver for DefaultConflictResolver {
    fn resolve(
        &self,
        results: &[NodeVerdict],
        consensus: &GlobalResult,
        invalid_proofs: usize,
    ) -> GlobalDecision {
        if invalid_proofs > 0 {
            return GlobalDecision::Conflict;
        }

        let has_approve = results
            .iter()
            .any(|result| matches!(result.decision, crate::types::NodeDecision::Approve));
        let has_reject = results
            .iter()
            .any(|result| matches!(result.decision, crate::types::NodeDecision::Reject));

        if has_approve && has_reject {
            GlobalDecision::Conflict
        } else {
            consensus.decision
        }
    }
}
