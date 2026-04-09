//! orch.rs — Canonical RR execution pipeline orchestrator.
//!
//! Pipeline:
//! Input -> DIM -> Policy -> Ruleset -> Hacetime -> Execute -> CESI -> ZE -> ALR

use alloc::vec::Vec;

pub type Bytes = Vec<u8>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SioInput {
    pub payload: Bytes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DimSnapshot {
    pub hash: [u8; 32],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PolicyStack {
    pub hash: [u8; 32],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ruleset {
    pub hash: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionOutput {
    pub output: Bytes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZeProof {
    pub proof_hash: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlrEntry {
    pub output: Bytes,
    pub ze_proof: ZeProof,
    pub dim_hash: [u8; 32],
    pub ruleset_hash: [u8; 32],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExecutionCapsule<'a> {
    pub payload: &'a [u8],
    pub ruleset_hash: [u8; 32],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrchError {
    HacetimeRejected,
    ExecutionFailed,
    CesiRejected,
    ZeFailed,
    AlrCommitFailed,
}

pub trait DimEngine {
    fn build(&self, input: &SioInput) -> DimSnapshot;
}

pub trait PolicyEngine {
    fn resolve(&self, dim: &DimSnapshot) -> PolicyStack;
}

pub trait RulesetEngine {
    fn compile(&self, dim: &DimSnapshot, policy: &PolicyStack) -> Ruleset;
}

pub trait Executor {
    fn run(&self, capsule: ExecutionCapsule<'_>) -> Result<ExecutionOutput, OrchError>;
}

pub trait HacetimeEngine {
    fn pre_validate(&self, input: &SioInput, dim: &DimSnapshot) -> Result<(), OrchError>;
    fn execute<E: Executor>(
        &self,
        executor: &E,
        capsule: ExecutionCapsule<'_>,
    ) -> Result<ExecutionOutput, OrchError>;
}

pub trait CesiEngine {
    fn pre_exec(&self, capsule: &ExecutionCapsule<'_>) -> Result<(), OrchError>;
    fn post_exec(&self, output: &ExecutionOutput) -> Result<(), OrchError>;
}

pub trait ZeEngine {
    fn generate(
        &self,
        dim: &DimSnapshot,
        ruleset: &Ruleset,
        output: &ExecutionOutput,
    ) -> Result<ZeProof, OrchError>;
}

pub trait AlrEngine {
    fn commit(
        &self,
        output: ExecutionOutput,
        ze: ZeProof,
        dim: &DimSnapshot,
        ruleset: &Ruleset,
    ) -> Result<AlrEntry, OrchError>;
}

pub struct RrOrchestrator<D, P, R, H, E, C, Z, A>
where
    D: DimEngine,
    P: PolicyEngine,
    R: RulesetEngine,
    H: HacetimeEngine,
    E: Executor,
    C: CesiEngine,
    Z: ZeEngine,
    A: AlrEngine,
{
    pub dim: D,
    pub policy: P,
    pub ruleset: R,
    pub hacetime: H,
    pub executor: E,
    pub cesi: C,
    pub ze: Z,
    pub alr: A,
}

impl<D, P, R, H, E, C, Z, A> RrOrchestrator<D, P, R, H, E, C, Z, A>
where
    D: DimEngine,
    P: PolicyEngine,
    R: RulesetEngine,
    H: HacetimeEngine,
    E: Executor,
    C: CesiEngine,
    Z: ZeEngine,
    A: AlrEngine,
{
    pub fn execute(&self, input: SioInput) -> Result<AlrEntry, OrchError> {
        let dim = self.dim.build(&input);
        let policy = self.policy.resolve(&dim);
        let ruleset = self.ruleset.compile(&dim, &policy);

        self.hacetime.pre_validate(&input, &dim)?;

        let capsule = ExecutionCapsule {
            payload: input.payload.as_slice(),
            ruleset_hash: ruleset.hash,
        };

        self.cesi.pre_exec(&capsule)?;
        let output = self.hacetime.execute(&self.executor, capsule)?;
        self.cesi.post_exec(&output)?;
        let ze = self.ze.generate(&dim, &ruleset, &output)?;

        self.alr.commit(output, ze, &dim, &ruleset)
    }
}
