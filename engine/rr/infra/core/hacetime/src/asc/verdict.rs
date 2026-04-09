//! Apply ASC verdict on execution result.

use crate::types::result::{ExecStatus, ExecutionResult};

pub fn apply_verdict(result: &ExecutionResult, asc: &[f32; 4]) -> ExecStatus {
    let weight: f32 = asc.iter().sum();
    if weight < 0.55 {
        return ExecStatus::Trap;
    }

    result.status
}
