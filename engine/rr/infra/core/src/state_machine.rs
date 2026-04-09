use crate::kernel::KernelEvent;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PipelineStage {
    Authority,
    Governance,
    RealityFlow,
    Strategy,
    Evidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExecState {
    EventReceived,
    KernelValidated,
    AuthorityVerified,
    GovernanceApproved,
    ContextComposed,
    ReactorExecuted,
    ExecutionComplete,
    BcaGenerated,
    CommitReady,
    Finalized,
    KernelRejected,
    AuthorityRejected,
    GovernanceRejected,
    ExecutionAborted,
    CommitFailed,
}

pub trait StateMachine {
    fn transition(&mut self, event: KernelEvent) -> ExecState;
    fn stage(&self) -> PipelineStage;
    fn state(&self) -> ExecState;
}
