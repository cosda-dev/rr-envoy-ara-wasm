#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod constraints;
pub mod error;
pub mod solver;
pub mod types;
pub mod verifier;
pub mod ze_bridge;

pub use constraints::{build_constraints, Constraint, ConstraintKind, ConstraintStatus};
pub use error::{Result, VerifyError};
pub use solver::{ConstraintSolver, DeterministicRuleSolver, SolverReport};
pub use types::{
    ProofBundle, VerificationInput, VerificationInvalid, VerificationResult, Violation,
};
pub use verifier::{verify_encoded_ir, verify_program};
pub use ze_bridge::{to_ze_circuit_statement, to_ze_public_inputs, ZePublicInputs};
