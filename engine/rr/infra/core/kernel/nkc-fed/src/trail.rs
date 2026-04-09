use alloc::vec::Vec;

use rr_ze_lite::{DeterministicHashEngine, Hash32};

use crate::types::{GlobalDecision, GlobalResult, NodeVerdict};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrailStage {
    Intake,
    ProofAccepted,
    ProofRejected,
    ConsensusFinalized,
    ConflictResolved,
    ProofAggregated,
    RootAnchored,
}

impl TrailStage {
    const fn tag(self) -> u8 {
        match self {
            Self::Intake => 1,
            Self::ProofAccepted => 2,
            Self::ProofRejected => 3,
            Self::ConsensusFinalized => 4,
            Self::ConflictResolved => 5,
            Self::ProofAggregated => 6,
            Self::RootAnchored => 7,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrailEntry {
    pub stage: TrailStage,
    pub node_id: Option<Hash32>,
    pub decision_code: u8,
    pub weight: u32,
    pub proof_hash: Hash32,
    pub timestamp: u64,
    pub digest: Hash32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionTrail {
    pub entries: Vec<TrailEntry>,
    pub total_inputs: u32,
    pub valid_inputs: u32,
    pub invalid_inputs: u32,
    pub trail_hash: Hash32,
}

impl Default for DecisionTrail {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            total_inputs: 0,
            valid_inputs: 0,
            invalid_inputs: 0,
            trail_hash: [0; 32],
        }
    }
}

impl DecisionTrail {
    pub fn record_input(&mut self, verdict: &NodeVerdict) {
        self.total_inputs = self.total_inputs.saturating_add(1);
        self.push(
            TrailStage::Intake,
            Some(verdict.node_id),
            verdict.decision.as_u8(),
            verdict.weight,
            verdict.proof_hash(),
            verdict.proof_timestamp(),
        );
    }

    pub fn record_proof_accepted(&mut self, verdict: &NodeVerdict) {
        self.valid_inputs = self.valid_inputs.saturating_add(1);
        self.push(
            TrailStage::ProofAccepted,
            Some(verdict.node_id),
            verdict.decision.as_u8(),
            verdict.weight,
            verdict.proof_hash(),
            verdict.proof_timestamp(),
        );
    }

    pub fn record_proof_rejected(&mut self, verdict: &NodeVerdict) {
        self.invalid_inputs = self.invalid_inputs.saturating_add(1);
        self.push(
            TrailStage::ProofRejected,
            Some(verdict.node_id),
            verdict.decision.as_u8(),
            verdict.weight,
            verdict.proof_hash(),
            verdict.proof_timestamp(),
        );
    }

    pub fn record_consensus(&mut self, consensus: &GlobalResult) {
        self.push(
            TrailStage::ConsensusFinalized,
            None,
            consensus.decision.as_u8(),
            consensus.total_weight,
            consensus_hash(consensus),
            0,
        );
    }

    pub fn record_resolution(&mut self, decision: GlobalDecision, invalid_proofs: u32) {
        let invalid = invalid_proofs.to_le_bytes();
        let proof_hash = DeterministicHashEngine::hash_parts(&[&invalid]);
        self.push(
            TrailStage::ConflictResolved,
            None,
            decision.as_u8(),
            invalid_proofs,
            proof_hash,
            0,
        );
    }

    pub fn record_aggregation(&mut self, root_hash: Hash32, timestamp: u64) {
        self.push(
            TrailStage::ProofAggregated,
            None,
            0,
            0,
            root_hash,
            timestamp,
        );
    }

    pub fn record_root(&mut self, root_hash: Hash32, timestamp: u64) {
        self.push(TrailStage::RootAnchored, None, 0, 0, root_hash, timestamp);
    }

    pub fn finalize(&mut self) -> Hash32 {
        self.recompute_hash();
        self.trail_hash
    }

    fn push(
        &mut self,
        stage: TrailStage,
        node_id: Option<Hash32>,
        decision_code: u8,
        weight: u32,
        proof_hash: Hash32,
        timestamp: u64,
    ) {
        let digest = digest(
            self.entries.len() as u32,
            stage,
            node_id,
            decision_code,
            weight,
            proof_hash,
            timestamp,
        );
        self.entries.push(TrailEntry {
            stage,
            node_id,
            decision_code,
            weight,
            proof_hash,
            timestamp,
            digest,
        });
        self.recompute_hash();
    }

    fn recompute_hash(&mut self) {
        let total = self.total_inputs.to_le_bytes();
        let valid = self.valid_inputs.to_le_bytes();
        let invalid = self.invalid_inputs.to_le_bytes();
        let mut parts: Vec<&[u8]> = self
            .entries
            .iter()
            .map(|entry| entry.digest.as_slice())
            .collect();
        parts.push(&total);
        parts.push(&valid);
        parts.push(&invalid);
        self.trail_hash = DeterministicHashEngine::hash_parts(&parts);
    }
}

fn digest(
    index: u32,
    stage: TrailStage,
    node_id: Option<Hash32>,
    decision_code: u8,
    weight: u32,
    proof_hash: Hash32,
    timestamp: u64,
) -> Hash32 {
    let index = index.to_le_bytes();
    let stage = [stage.tag()];
    let decision = [decision_code];
    let weight = weight.to_le_bytes();
    let timestamp = timestamp.to_le_bytes();
    let node_id = node_id.unwrap_or([0; 32]);

    DeterministicHashEngine::hash_parts(&[
        &index,
        &stage,
        &node_id,
        &decision,
        &weight,
        &proof_hash,
        &timestamp,
    ])
}

fn consensus_hash(consensus: &GlobalResult) -> Hash32 {
    let approve = consensus.approve_weight.to_le_bytes();
    let reject = consensus.reject_weight.to_le_bytes();
    let defer = consensus.defer_weight.to_le_bytes();
    let total = consensus.total_weight.to_le_bytes();
    let threshold = consensus.threshold.to_le_bytes();
    let participants = consensus.participants.to_le_bytes();
    let decision = [consensus.decision.as_u8()];

    DeterministicHashEngine::hash_parts(&[
        &approve,
        &reject,
        &defer,
        &total,
        &threshold,
        &participants,
        &decision,
    ])
}
