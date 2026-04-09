use crate::astc::Astc;
use crate::proof::ZeProof;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlrStatus {
    Accepted,
    Rejected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactRef {
    pub id: [u8; 32],
    pub hash: [u8; 32],
    pub size: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alr {
    pub status: AlrStatus,
    pub output: Vec<u8>,
    pub artifacts: Vec<ArtifactRef>,
    pub dage_hash: [u8; 32],
    pub energy_used: u64,
    pub astc: Astc,
    pub proof: Option<ZeProof>,
}

