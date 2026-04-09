#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod abi;
mod aggregator;
mod consensus;
mod pipeline;
mod resolver;
mod root;
mod trail;
mod types;

pub use abi::{
    AbiDecodeError, FederatedReportAbi, GlobalVerdictAbi, NodeVerdictAbi, TrailSnapshotAbi,
};
pub use aggregator::{
    AggregationInput, DeterministicProofAggregator, ProofAggregationError, ProofAggregator,
};
pub use consensus::{FederatedConsensus, WeightedFederatedConsensus};
pub use pipeline::{federated_pipeline, FederatedPipelineError, FederatedReport};
pub use resolver::{ConflictResolver, DefaultConflictResolver};
pub use root::{RollingRootManager, RootManager};
pub use trail::{DecisionTrail, TrailEntry, TrailStage};
pub use types::{
    AbiVersion, AggregatedProof, GlobalDecision, GlobalResult, GlobalVerdict, NodeDecision,
    NodeVerdict,
};
