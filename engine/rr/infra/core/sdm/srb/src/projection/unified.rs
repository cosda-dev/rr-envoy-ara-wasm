//! Unified projection traits and hasher.

use crate::core::{Bytes32, ProjectionResult, SrbCommitEvent};

pub trait QideEngine {
    fn project_identity(&mut self, event: &SrbCommitEvent) -> ProjectionResult;
    fn rollback_projection(&mut self, projection_id: &Bytes32) -> Result<(), &'static str>;
}

pub trait HkteEngine {
    fn project_knowledge(&mut self, event: &SrbCommitEvent) -> ProjectionResult;
    fn rollback_projection(&mut self, projection_id: &Bytes32) -> Result<(), &'static str>;
}

pub trait AcmeEngine {
    fn attach_receipt(&mut self, event: &SrbCommitEvent) -> ProjectionResult;
    fn rollback_projection(&mut self, projection_id: &Bytes32) -> Result<(), &'static str>;
}

pub trait ProjectionHasher {
    fn hash(input: &[u8]) -> Bytes32;
}
