//! Core SRB types shared across engines.

pub type Bytes32 = [u8; 32];
pub type Bytes64 = [u8; 64];

pub type Slot = u64;
pub type Hlc = u64;
pub type Weight = u128;
pub type Epoch = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectionStatus {
    Applied,
    Skipped,
    Conflict,
    ReceiptInvalid,
    Error,
}

#[derive(Clone, Debug)]
pub struct SrbCommitEvent {
    pub commit_id: Bytes32,
    pub slot: Slot,
    pub root_hash: Bytes32,
    pub actor_id: Bytes32,
    pub receipt_ref: Option<Bytes32>,
    pub hlc: Hlc,
    pub avaty_weight: Weight,
    pub ahron_epoch: Epoch,
}

#[derive(Clone, Debug)]
pub struct ProjectionResult {
    pub projection_id: Bytes32,
    pub status: ProjectionStatus,
    pub index_ref: Option<Bytes32>,
    pub error: Option<&'static str>,
}

impl ProjectionResult {
    pub fn success(projection_id: Bytes32, index_ref: Option<Bytes32>) -> Self {
        Self {
            projection_id,
            status: ProjectionStatus::Applied,
            index_ref,
            error: None,
        }
    }

    pub fn skipped(projection_id: Bytes32) -> Self {
        Self {
            projection_id,
            status: ProjectionStatus::Skipped,
            index_ref: None,
            error: Some("projection already applied"),
        }
    }

    pub fn conflict(projection_id: Bytes32, reason: &'static str) -> Self {
        Self {
            projection_id,
            status: ProjectionStatus::Conflict,
            index_ref: None,
            error: Some(reason),
        }
    }

    pub fn error(projection_id: Bytes32, reason: &'static str) -> Self {
        Self {
            projection_id,
            status: ProjectionStatus::Error,
            index_ref: None,
            error: Some(reason),
        }
    }
}
