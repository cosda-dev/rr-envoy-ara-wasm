use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConsensusDecision {
    Approve,
    Reject,
    Escalate,
    QuorumNotReached,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AscDecision {
    Allow,
    Deny,
}

#[derive(Debug, Clone)]
pub struct AscResult {
    pub actor_id: String,
    pub weight: f32,
    pub decision: AscDecision,
}

#[derive(Debug, Clone)]
pub struct AcmContext {
    pub proposal_id: String,
    pub participants: Vec<AscResult>,
    pub required_quorum: f32,
}

impl AcmContext {
    pub fn empty() -> Self {
        Self {
            proposal_id: String::new(),
            participants: Vec::new(),
            required_quorum: 0.66,
        }
    }

    /// Build a context from ASC outputs with deterministic ordering.
    pub fn from_asc_results(
        proposal_id: String,
        mut participants: Vec<AscResult>,
        required_quorum: f32,
    ) -> Self {
        participants.sort_by(|a, b| a.actor_id.cmp(&b.actor_id));
        Self {
            proposal_id,
            participants,
            required_quorum,
        }
    }
}

pub trait AcmConsensus {
    fn decide(&self, ctx: AcmContext) -> ConsensusDecision;
}

pub struct AcmEngine;

impl AcmEngine {
    pub fn evaluate(ctx: &AcmContext) -> ConsensusDecision {
        if ctx.participants.is_empty() {
            return ConsensusDecision::QuorumNotReached;
        }

        let total_weight: f32 = ctx.participants.iter().map(|p| p.weight).sum();
        if total_weight <= 0.0 {
            return ConsensusDecision::QuorumNotReached;
        }

        let approve_weight: f32 = ctx
            .participants
            .iter()
            .filter(|p| matches!(p.decision, AscDecision::Allow))
            .map(|p| p.weight)
            .sum();

        let ratio = approve_weight / total_weight;

        if ratio >= ctx.required_quorum {
            ConsensusDecision::Approve
        } else if ratio < 0.3 {
            ConsensusDecision::Reject
        } else {
            ConsensusDecision::QuorumNotReached
        }
    }
}
