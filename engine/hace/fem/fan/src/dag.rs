use crate::types::{Provider, ResolveError};
use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecMode {
    Single,
    Parallel,
    Race,
    Fallback,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DagNode {
    pub pfid: [u8; 16],
    pub mode: ExecMode,
}

/// Deterministic mode choice from provider set and policy pressure.
pub fn choose_mode(provider_count: usize, latency_pressure: bool, eco_pressure: bool) -> ExecMode {
    if provider_count <= 1 {
        return ExecMode::Single;
    }
    if latency_pressure {
        return ExecMode::Race;
    }
    if eco_pressure {
        return ExecMode::Fallback;
    }
    ExecMode::Parallel
}

/// Build a simple deterministic execution lane from sorted providers.
pub fn build_lane(providers: &[Provider], mode: ExecMode) -> Result<Vec<DagNode>, ResolveError> {
    if providers.is_empty() {
        return Err(ResolveError::EmptyProviders);
    }

    let mut nodes = Vec::with_capacity(providers.len());
    let mut i = 0usize;
    while i < providers.len() {
        nodes.push(DagNode {
            pfid: providers[i].pfid,
            mode,
        });
        i += 1;
    }
    Ok(nodes)
}
