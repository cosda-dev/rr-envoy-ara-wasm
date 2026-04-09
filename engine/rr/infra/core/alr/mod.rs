//! rr-infra-alr-core
//! ALR builder and verifier: binds output + DAG + artifact refs + ASTC.

pub mod astc;
pub mod builder;
pub mod commit;
pub mod proof;
pub mod types;
pub mod verifier;
pub mod ze_lite;

pub use astc::Astc;
pub use builder::AlrBuilder;
pub use commit::{
    are_pipeline, AlrRecord, CommitError, CommitStatus, CommitVerdict,
    DeterministicAlrRecordBuilder, DeterministicAreVerifier, LedgerWriter, NoopStateApplier,
    ReplayReceipt, StateApplier, VerificationLevel, AREVerifier, ALRBuilder,
};
pub use proof::{ProofEngine, ZeProof};
pub use types::{Alr, AlrStatus, ArtifactRef};
pub use verifier::{AlrVerifier, VerifyError, VerifyInput, VerifyResult};
pub use ze_lite::{AmbientStatement, ZeSlot};
