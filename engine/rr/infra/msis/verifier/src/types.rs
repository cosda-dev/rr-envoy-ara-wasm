use alloc::vec::Vec;

use rr_infra_msis_core::MsisInstruction;
use rr_ze_lite::Hash32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerificationInput<'a> {
    pub program: &'a [MsisInstruction],
    pub fah: Hash32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    pub instruction_id: u32,
    pub code: &'static str,
    pub detail: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationInvalid {
    pub violations: Vec<Violation>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProofBundle {
    pub ir_hash: Hash32,
    pub constraint_set_hash: Hash32,
    pub solver_hash: Hash32,
    pub trace_hash: Hash32,
    pub public_input_hash: Hash32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerificationResult {
    Valid(ProofBundle),
    Invalid(VerificationInvalid),
}
