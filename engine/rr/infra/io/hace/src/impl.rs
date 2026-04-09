//! Core driver trait and operation result types for HACE I/O.

use crate::buffer::{IoBufferId, IoCursor};
use crate::event::{IoEventId, IoEventKind};
use crate::evidence::{AlrRef, EvidenceHash};
use crate::handle::{IoHandle, IoScope};
use crate::policy::{IoMode, IoPermission, IoPolicyId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IoOpError {
    PermissionDenied,
    InvalidHandle,
    PolicyViolation,
    CapacityExceeded,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IoOpEvidence {
    pub event_id: IoEventId,
    pub kind: IoEventKind,
    pub alr_ref: AlrRef,
    pub hash: EvidenceHash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IoOpResult {
    pub cursor: IoCursor,
    pub processed_bytes: u32,
    pub evidence: IoOpEvidence,
}

pub trait HaceIoDriver {
    fn open(
        &self,
        scope: IoScope,
        policy: IoPolicyId,
        permission: IoPermission,
        mode: IoMode,
    ) -> Result<IoHandle, IoOpError>;

    fn read(
        &self,
        handle: IoHandle,
        buffer: IoBufferId,
        cursor: IoCursor,
    ) -> Result<IoOpResult, IoOpError>;

    fn write(
        &self,
        handle: IoHandle,
        buffer: IoBufferId,
        cursor: IoCursor,
        bytes: u32,
    ) -> Result<IoOpResult, IoOpError>;

    fn close(&self, handle: IoHandle) -> Result<IoOpEvidence, IoOpError>;
}

