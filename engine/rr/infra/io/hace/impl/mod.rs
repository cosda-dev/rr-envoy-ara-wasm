//! Implementation bindings for hace_io drivers.
//!
//! This module is kept `no_std` and authority-bound. Driver adapters
//! should be minimal and return evidence for every operation.

use core::result::Result;

use crate::{
    AlrRef, EvidenceHash, IoBufferId, IoChannel, IoCursor, IoEventId, IoEventKind, IoHandle,
    IoMode, IoPermission, IoScope,
};

pub struct IoOpEvidence {
    pub alr_ref: AlrRef,
    pub evidence_hash: EvidenceHash,
}

pub struct IoOpResult {
    pub event_id: IoEventId,
    pub kind: IoEventKind,
    pub evidence: IoOpEvidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoOpError {
    Unauthorized,
    InvalidHandle,
    Unsupported,
    BufferError,
    DeviceFault,
}

pub trait HaceIoDriver: Send + Sync {
    fn open(
        &self,
        scope: IoScope,
        channel: IoChannel,
        mode: IoMode,
        permission: IoPermission,
    ) -> Result<IoHandle, IoOpError>;

    fn read(
        &self,
        handle: IoHandle,
        buffer: IoBufferId,
        cursor: IoCursor,
        len: u32,
    ) -> Result<IoOpResult, IoOpError>;

    fn write(
        &self,
        handle: IoHandle,
        buffer: IoBufferId,
        cursor: IoCursor,
        len: u32,
    ) -> Result<IoOpResult, IoOpError>;

    fn flush(&self, handle: IoHandle) -> Result<IoOpResult, IoOpError>;

    fn close(&self, handle: IoHandle) -> Result<IoOpResult, IoOpError>;
}

pub mod network;
pub mod storage;
