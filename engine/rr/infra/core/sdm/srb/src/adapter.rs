//! Default adapter for multi-device Rosa scale.

use crate::core::{ProjectionResult, SrbCommitEvent};

pub trait ProjectionAdapter {
    fn project(&mut self, event: &SrbCommitEvent) -> ProjectionResult;
}
