use alloc::string::String;
use alloc::vec::Vec;

use hace_infra_io_rac_gate::stream::{RacNodeDecision, RacNodeVerdict as RacNodeVerdictEnvelope};
use rr_infra_alr_core::commit::{
    CommitStatus as AlrCommitStatus, CommitVerdict as AlrCommitVerdict,
};
use rr_ze_lite::{Hash32, ZELiteProof};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum NodeDecision {
    Approve,
    Reject,
    Defer,
}

impl NodeDecision {
    pub const fn as_u8(self) -> u8 {
        match self {
            Self::Approve => 1,
            Self::Reject => 2,
            Self::Defer => 3,
        }
    }
}

impl TryFrom<u8> for NodeDecision {
    type Error = u8;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Approve),
            2 => Ok(Self::Reject),
            3 => Ok(Self::Defer),
            other => Err(other),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum GlobalDecision {
    Approve,
    Reject,
    Conflict,
}

impl GlobalDecision {
    pub const fn as_u8(self) -> u8 {
        match self {
            Self::Approve => 1,
            Self::Reject => 2,
            Self::Conflict => 3,
        }
    }
}

impl TryFrom<u8> for GlobalDecision {
    type Error = u8;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Approve),
            2 => Ok(Self::Reject),
            3 => Ok(Self::Conflict),
            other => Err(other),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AbiVersion {
    pub major: u8,
    pub minor: u8,
}

impl AbiVersion {
    pub const V1_0: Self = Self { major: 1, minor: 0 };
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeVerdict {
    pub node_id: Hash32,
    pub decision: NodeDecision,
    pub weight: u32,
    pub proof: ZELiteProof,
    pub signature: Vec<u8>,
}

impl NodeVerdict {
    pub fn node_label(&self) -> String {
        hex_string(self.node_id)
    }

    pub fn proof_timestamp(&self) -> u64 {
        self.proof.timestamp
    }

    pub fn proof_hash(&self) -> Hash32 {
        self.proof.proof_hash
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlobalResult {
    pub decision: GlobalDecision,
    pub approve_weight: u32,
    pub reject_weight: u32,
    pub defer_weight: u32,
    pub total_weight: u32,
    pub threshold: u32,
    pub participants: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AggregatedProof {
    pub root_hash: Hash32,
    pub decision: GlobalDecision,
    pub weight_commitment: Hash32,
    pub aggregated_signature: Vec<u8>,
    pub proof_refs: Vec<Hash32>,
    pub global_proof: ZELiteProof,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlobalVerdict {
    pub abi_version: AbiVersion,
    pub status: GlobalDecision,
    pub total_weight: u32,
    pub root_hash: Hash32,
    pub trail_hash: Hash32,
    pub proof: AggregatedProof,
}

impl TryFrom<RacNodeVerdictEnvelope> for NodeVerdict {
    type Error = &'static str;

    fn try_from(value: RacNodeVerdictEnvelope) -> Result<Self, Self::Error> {
        Ok(Self {
            node_id: value.node_id,
            decision: match value.decision {
                RacNodeDecision::Approve => NodeDecision::Approve,
                RacNodeDecision::Reject => NodeDecision::Reject,
                RacNodeDecision::Defer => NodeDecision::Defer,
            },
            weight: value.weight,
            proof: ZELiteProof {
                version: "1.0",
                execution_hash: value.proof.execution_hash,
                dim_hash: value.proof.dim_hash,
                input_hash: value.proof.input_hash,
                consensus_root: value.proof.consensus_root,
                mmr_root: value.proof.mmr_root,
                signature_bundle: value.proof.signature_bundle,
                timestamp: value.proof.timestamp,
                proof_hash: value.proof.proof_hash,
            },
            signature: value.signature,
        })
    }
}

impl GlobalVerdict {
    pub fn to_commit_verdict(&self) -> AlrCommitVerdict {
        AlrCommitVerdict {
            id: hex_string(self.root_hash),
            status: match self.status {
                GlobalDecision::Approve => AlrCommitStatus::Approve,
                GlobalDecision::Reject => AlrCommitStatus::Reject,
                GlobalDecision::Conflict => AlrCommitStatus::Defer,
            },
            weight: self.total_weight,
            reason: match self.status {
                GlobalDecision::Approve => String::from("federated consensus approved"),
                GlobalDecision::Reject => String::from("federated consensus rejected"),
                GlobalDecision::Conflict => String::from("federated consensus conflict"),
            },
            timestamp: self.proof.global_proof.timestamp,
        }
    }
}

pub(crate) fn hex_string(hash: Hash32) -> String {
    use core::fmt::Write as _;

    let mut out = String::with_capacity(64);
    for byte in hash {
        let _ = write!(out, "{byte:02x}");
    }
    out
}
