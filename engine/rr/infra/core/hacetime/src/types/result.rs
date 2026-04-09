//! Execution result types.

use alloc::vec::Vec;

use crate::metering::AepSnapshot;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecStatus {
    Ok,
    Trap,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionResult {
    pub status: ExecStatus,
    pub output: Vec<u8>,
    pub evidence_hash: [u8; 32],
    pub artifacts: Vec<Vec<u8>>,
    pub metering: AepSnapshot,
}
