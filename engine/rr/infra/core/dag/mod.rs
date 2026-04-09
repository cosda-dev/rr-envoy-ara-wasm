//! rr-infra-dag-core
//! Deterministic DAG + Merkle/MMR utilities for RR execution evidence.

pub mod builder;
pub mod causality;
pub mod hash;
pub mod merkle;
pub mod mmr;
pub mod stream;
pub mod types;

pub use builder::{build_from_execution, build_from_hasi};
pub use causality::{CausalityError, CausalityLock};
pub use hash::{hash_bytes, hash_node_material};
pub use merkle::{InclusionProof, MerkleDag};
pub use mmr::{Mmr, MmrNode, MmrProof};
pub use stream::{DagEvent, DagStream};
pub use types::{Dag, Edge, Node, NodeId, NodeKind};

#[cfg(feature = "legacy_runtime")]
pub mod canonical;
#[cfg(feature = "legacy_runtime")]
pub mod hooks;
#[cfg(feature = "legacy_runtime")]
pub mod runtime;
#[cfg(feature = "legacy_runtime")]
pub mod scheduler;
