use alloc::vec::Vec;

use rr_ze_lite::ZELiteProof;

use crate::pipeline::FederatedReport;
use crate::trail::DecisionTrail;
use crate::types::{AbiVersion, GlobalDecision, GlobalVerdict, NodeDecision, NodeVerdict};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbiDecodeError {
    InvalidNodeDecision(u8),
    InvalidGlobalDecision(u8),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeVerdictAbi {
    pub abi_version: AbiVersion,
    pub node_id: [u8; 32],
    pub decision: u8,
    pub weight: u32,
    pub proof: ZELiteProof,
    pub signature: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlobalVerdictAbi {
    pub abi_version: AbiVersion,
    pub status: u8,
    pub total_weight: u32,
    pub root_hash: [u8; 32],
    pub trail_hash: [u8; 32],
    pub proof_hash: [u8; 32],
    pub aggregation_root: [u8; 32],
    pub weight_commitment: [u8; 32],
    pub timestamp: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrailSnapshotAbi {
    pub abi_version: AbiVersion,
    pub entries: u32,
    pub total_inputs: u32,
    pub valid_inputs: u32,
    pub invalid_inputs: u32,
    pub trail_hash: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FederatedReportAbi {
    pub abi_version: AbiVersion,
    pub status: u8,
    pub approve_weight: u32,
    pub reject_weight: u32,
    pub defer_weight: u32,
    pub total_weight: u32,
    pub threshold: u32,
    pub participants: u32,
    pub valid_inputs: u32,
    pub invalid_inputs: u32,
    pub root_hash: [u8; 32],
    pub trail_hash: [u8; 32],
    pub proof_hash: [u8; 32],
    pub timestamp: u64,
}

impl TryFrom<NodeVerdictAbi> for NodeVerdict {
    type Error = AbiDecodeError;

    fn try_from(value: NodeVerdictAbi) -> Result<Self, Self::Error> {
        Ok(Self {
            node_id: value.node_id,
            decision: NodeDecision::try_from(value.decision)
                .map_err(AbiDecodeError::InvalidNodeDecision)?,
            weight: value.weight,
            proof: value.proof,
            signature: value.signature,
        })
    }
}

impl From<&NodeVerdict> for NodeVerdictAbi {
    fn from(value: &NodeVerdict) -> Self {
        Self {
            abi_version: AbiVersion::V1_0,
            node_id: value.node_id,
            decision: value.decision.as_u8(),
            weight: value.weight,
            proof: value.proof.clone(),
            signature: value.signature.clone(),
        }
    }
}

impl TryFrom<GlobalVerdictAbi> for GlobalVerdict {
    type Error = AbiDecodeError;

    fn try_from(value: GlobalVerdictAbi) -> Result<Self, Self::Error> {
        Ok(Self {
            abi_version: value.abi_version,
            status: GlobalDecision::try_from(value.status)
                .map_err(AbiDecodeError::InvalidGlobalDecision)?,
            total_weight: value.total_weight,
            root_hash: value.root_hash,
            trail_hash: value.trail_hash,
            proof: crate::types::AggregatedProof {
                root_hash: value.aggregation_root,
                decision: GlobalDecision::try_from(value.status)
                    .map_err(AbiDecodeError::InvalidGlobalDecision)?,
                weight_commitment: value.weight_commitment,
                aggregated_signature: Vec::new(),
                proof_refs: Vec::new(),
                global_proof: ZELiteProof {
                    version: "1.0",
                    execution_hash: [0; 32],
                    dim_hash: [0; 32],
                    input_hash: [0; 32],
                    consensus_root: value.aggregation_root,
                    mmr_root: [0; 32],
                    signature_bundle: Vec::new(),
                    timestamp: value.timestamp,
                    proof_hash: value.proof_hash,
                },
            },
        })
    }
}

impl From<&GlobalVerdict> for GlobalVerdictAbi {
    fn from(value: &GlobalVerdict) -> Self {
        Self {
            abi_version: value.abi_version,
            status: value.status.as_u8(),
            total_weight: value.total_weight,
            root_hash: value.root_hash,
            trail_hash: value.trail_hash,
            proof_hash: value.proof.global_proof.proof_hash,
            aggregation_root: value.proof.root_hash,
            weight_commitment: value.proof.weight_commitment,
            timestamp: value.proof.global_proof.timestamp,
        }
    }
}

impl From<&DecisionTrail> for TrailSnapshotAbi {
    fn from(value: &DecisionTrail) -> Self {
        Self {
            abi_version: AbiVersion::V1_0,
            entries: value.entries.len() as u32,
            total_inputs: value.total_inputs,
            valid_inputs: value.valid_inputs,
            invalid_inputs: value.invalid_inputs,
            trail_hash: value.trail_hash,
        }
    }
}

impl From<&FederatedReport> for FederatedReportAbi {
    fn from(value: &FederatedReport) -> Self {
        Self {
            abi_version: value.verdict.abi_version,
            status: value.verdict.status.as_u8(),
            approve_weight: value.consensus.approve_weight,
            reject_weight: value.consensus.reject_weight,
            defer_weight: value.consensus.defer_weight,
            total_weight: value.consensus.total_weight,
            threshold: value.consensus.threshold,
            participants: value.consensus.participants,
            valid_inputs: value.trail.valid_inputs,
            invalid_inputs: value.trail.invalid_inputs,
            root_hash: value.verdict.root_hash,
            trail_hash: value.verdict.trail_hash,
            proof_hash: value.verdict.proof.global_proof.proof_hash,
            timestamp: value.verdict.proof.global_proof.timestamp,
        }
    }
}
