use crate::acm::AcmConsensus;
use crate::arm::{Action, ArmManager};
use crate::bca::BcaAttestor;
use crate::hbus::{HookBus, HookContext, HookResult};
use crate::hrh::{
    HookPayload, HookVerdict, HrhRegistry, FLAG_STAGE_AUTHORITY, FLAG_STAGE_EVIDENCE,
    FLAG_STAGE_EXECUTE, FLAG_STAGE_GOVERNANCE, FLAG_STAGE_STRATEGY,
};
use crate::kernel::KernelEvent;
use crate::memory_guard::MemoryBoundary;
use crate::nep_runtime::{NepOutcome, NepPacket, NepRegistryError, NepRuntime};
use crate::rcm::{ContractContext, RcmResolver};
use crate::rsm::{RsmPlanner, StrategyContext};
use crate::scheduler::Scheduler;
use crate::state_machine::{ExecState, PipelineStage, StateMachine};
use crate::traits::acm::AcmContext;
use rr_infra_dna::{ApeHookpoint, FemHookpoint, HookpointId, MeHookpoint};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RuntimeConfig;

pub struct RoydaRuntime<S, M, HR, H, G, A, R, C, B, P>
where
    S: Scheduler,
    M: StateMachine,
    HR: HrhRegistry,
    H: HookBus,
    G: MemoryBoundary,
    A: ArmManager,
    R: RcmResolver,
    C: AcmConsensus,
    B: BcaAttestor<Input = (alloc::string::String, alloc::string::String)>,
    P: RsmPlanner,
{
    scheduler: S,
    state_machine: M,
    hrh: HR,
    hook_bus: H,
    memory_guard: G,
    arm: A,
    rcm: R,
    acm: C,
    bca: B,
    rsm: P,
}

impl<S, M, HR, H, G, A, R, C, B, P> RoydaRuntime<S, M, HR, H, G, A, R, C, B, P>
where
    S: Scheduler,
    M: StateMachine,
    HR: HrhRegistry,
    H: HookBus,
    G: MemoryBoundary,
    A: ArmManager,
    R: RcmResolver,
    C: AcmConsensus,
    B: BcaAttestor<Input = (alloc::string::String, alloc::string::String)>,
    P: RsmPlanner,
{
    pub fn boot(
        _config: RuntimeConfig,
        scheduler: S,
        state_machine: M,
        hrh: HR,
        hook_bus: H,
        memory_guard: G,
        arm: A,
        rcm: R,
        acm: C,
        bca: B,
        rsm: P,
    ) -> Self {
        Self {
            scheduler,
            state_machine,
            hrh,
            hook_bus,
            memory_guard,
            arm,
            rcm,
            acm,
            bca,
            rsm,
        }
    }

    pub fn step(&mut self, event: KernelEvent) -> ExecState {
        if !self.memory_guard.allow() {
            return ExecState::ExecutionAborted;
        }

        let _tick = self.scheduler.schedule(event);

        let state = self.state_machine.transition(event);
        match self.state_machine.stage() {
            PipelineStage::Authority => {
                if let Some(abort) = self.hrh_gate(PipelineStage::Authority) {
                    return abort;
                }
                if let HookResult::Abort(_) | HookResult::Rejected(_) =
                    self.hook_bus.run_pre_authority(&mut HookContext {
                        payload: alloc::vec::Vec::new(),
                        soul_context: None,
                        flags: FLAG_STAGE_AUTHORITY,
                    })
                {
                    return ExecState::AuthorityRejected;
                }
                let _authority = self.arm.authorize(Action(0));
                let _ = self.hook_bus.run_post_authority(&mut HookContext {
                    payload: alloc::vec::Vec::new(),
                    soul_context: None,
                    flags: FLAG_STAGE_AUTHORITY,
                });
            }
            PipelineStage::Governance => {
                if let Some(abort) = self.hrh_gate(PipelineStage::Governance) {
                    return abort;
                }
                if let HookResult::Abort(_) | HookResult::Rejected(_) =
                    self.hook_bus.run_pre_governance(&mut HookContext {
                        payload: alloc::vec::Vec::new(),
                        soul_context: None,
                        flags: FLAG_STAGE_GOVERNANCE,
                    })
                {
                    return ExecState::GovernanceRejected;
                }
                let _rules = self.rcm.resolve(ContractContext(0));
                let _consensus = self.acm.decide(AcmContext::empty());
                let _ = self.hook_bus.run_post_governance(&mut HookContext {
                    payload: alloc::vec::Vec::new(),
                    soul_context: None,
                    flags: FLAG_STAGE_GOVERNANCE,
                });
            }
            PipelineStage::RealityFlow => {
                if let Some(abort) = self.hrh_gate(PipelineStage::RealityFlow) {
                    return abort;
                }
                if let HookResult::Abort(_) | HookResult::Rejected(_) =
                    self.hook_bus.run_pre_execution(&mut HookContext {
                        payload: alloc::vec::Vec::new(),
                        soul_context: None,
                        flags: FLAG_STAGE_EXECUTE,
                    })
                {
                    return ExecState::ExecutionAborted;
                }
                let _ = self.hook_bus.run_post_execution(&mut HookContext {
                    payload: alloc::vec::Vec::new(),
                    soul_context: None,
                    flags: FLAG_STAGE_EXECUTE,
                });
            }
            PipelineStage::Strategy => {
                if let Some(abort) = self.hrh_gate(PipelineStage::Strategy) {
                    return abort;
                }
                let _plan = self.rsm.plan(StrategyContext {
                    seed: 0,
                    actor_id: 0,
                    intent_id: 0,
                });
            }
            PipelineStage::Evidence => {
                if let Some(abort) = self.hrh_gate(PipelineStage::Evidence) {
                    return abort;
                }
                if let HookResult::Abort(_) | HookResult::Rejected(_) =
                    self.hook_bus.run_pre_commit(&mut HookContext {
                        payload: alloc::vec::Vec::new(),
                        soul_context: None,
                        flags: FLAG_STAGE_EVIDENCE,
                    })
                {
                    return ExecState::CommitFailed;
                }
                let input = (alloc::string::String::new(), alloc::string::String::new());
                let record = match self.bca.attest(input) {
                    Ok(record) => record,
                    Err(_) => return ExecState::CommitFailed,
                };
                let verified = self.bca.verify(&record).unwrap_or(false);
                if !verified {
                    return ExecState::CommitFailed;
                }
                let _ = self.hook_bus.run_post_commit(&mut HookContext {
                    payload: alloc::vec::Vec::new(),
                    soul_context: None,
                    flags: FLAG_STAGE_EVIDENCE,
                });
            }
        }

        state
    }

    /// Execute one runtime step and then run owner-bound NEP particles for
    /// the resolved stage (FEM/APE/ME canonical mapping).
    pub fn step_with_particles(
        &mut self,
        event: KernelEvent,
        runtime: &NepRuntime,
        packet: &mut NepPacket,
    ) -> ExecState {
        let state = self.step(event);
        let stage = self.state_machine.stage();

        if matches!(
            state,
            ExecState::AuthorityRejected
                | ExecState::GovernanceRejected
                | ExecState::ExecutionAborted
                | ExecState::CommitFailed
        ) {
            return state;
        }

        match run_stage_particles(runtime, stage, packet) {
            Ok(NepOutcome::Pass | NepOutcome::Modify) => state,
            Ok(NepOutcome::Reject) => stage_reject_state(stage),
            Err(_) => ExecState::ExecutionAborted,
        }
    }

    /// T46: HRH Gate Lock — atomic admit → execute.
    /// FIX: Temporary IPO pass-through — spin::RwLock used implicitly via HrhManager.
    /// ERA5: In distributed mode, wrap in consensus quorum lock (ACM-based).
    /// Invariant: Once HRH admits, pipeline stage MUST execute without state mutation
    /// from other actors until hook chain completes (GAKES atomic window).
    fn hrh_gate(&self, stage: PipelineStage) -> Option<ExecState> {
        // T46: Atomic critical section BEGIN
        // Currently single-threaded runtime — RoydaRuntime<...> holds &mut self in step().
        // No concurrent access possible → admit + execute are already atomic.
        // ERA5 distributed: wrap hrh.admit() + hook_bus.run_* in spin::Mutex or ACM token.
        let payload = HookPayload::new(stage_flag(stage), None, 5);

        match self.hrh.admit(&payload) {
            HookVerdict::Permit => None, // → execute proceeds (atomic window open)
            HookVerdict::Reject(_) => Some(stage_reject_state(stage)), // → gate closed
            HookVerdict::Violation(_) => Some(ExecState::ExecutionAborted), // → hard stop
        }
        // T46: Atomic critical section END (hook_bus.run_* called by caller immediately after)
    }
}

fn stage_flag(stage: PipelineStage) -> u32 {
    match stage {
        PipelineStage::Authority => FLAG_STAGE_AUTHORITY,
        PipelineStage::Governance => FLAG_STAGE_GOVERNANCE,
        PipelineStage::RealityFlow => FLAG_STAGE_EXECUTE,
        PipelineStage::Strategy => FLAG_STAGE_STRATEGY,
        PipelineStage::Evidence => FLAG_STAGE_EVIDENCE,
    }
}

fn stage_reject_state(stage: PipelineStage) -> ExecState {
    match stage {
        PipelineStage::Authority => ExecState::AuthorityRejected,
        PipelineStage::Governance => ExecState::GovernanceRejected,
        PipelineStage::Evidence => ExecState::CommitFailed,
        PipelineStage::Strategy | PipelineStage::RealityFlow => ExecState::ExecutionAborted,
    }
}

/// Map runtime stage to canonical owner hookpoint (FEM/APE/ME).
pub fn stage_hookpoint(stage: PipelineStage) -> HookpointId {
    match stage {
        PipelineStage::Authority => HookpointId::Ape(ApeHookpoint::Policy),
        PipelineStage::Governance => HookpointId::Me(MeHookpoint::Merge),
        PipelineStage::RealityFlow => HookpointId::Fem(FemHookpoint::Exec),
        PipelineStage::Strategy => HookpointId::Ape(ApeHookpoint::Select),
        PipelineStage::Evidence => HookpointId::Fem(FemHookpoint::Emit),
    }
}

/// Execute injected NEP particles for a stage.
///
/// This bridge keeps runtime generics unchanged while allowing deterministic
/// particle execution through owner hookpoints.
pub fn run_stage_particles(
    runtime: &NepRuntime,
    stage: PipelineStage,
    packet: &mut NepPacket,
) -> Result<NepOutcome, NepRegistryError> {
    runtime.execute(stage_hookpoint(stage), packet)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;
    use alloc::sync::Arc;

    use super::{ExecState, PipelineStage, RoydaRuntime, RuntimeConfig};
    use crate::acm::{AcmConsensus, AcmContext, ConsensusDecision};
    use crate::arm::{Action, ArmManager, AuthorityVerdict};
    use crate::bca::{BcaAttestor, BcaRecord};
    use crate::hbus::{HookBus, HookContext, HookResult};
    use crate::hrh::{HookPayload, HookRejection, HookVerdict, HookViolation, HrhRegistry};
    use crate::hrh::{
        FLAG_STAGE_AUTHORITY, FLAG_STAGE_EVIDENCE, FLAG_STAGE_EXECUTE, FLAG_STAGE_GOVERNANCE,
        FLAG_STAGE_STRATEGY,
    };
    use crate::kernel::{KernelEvent, KernelEventId};
    use crate::memory_guard::MemoryBoundary;
    use crate::rcm::{ContractContext, RcmResolver, RuleResolution};
    use crate::rsm::{ExecutionPlan, RsmPlanner, StrategyContext};
    use crate::scheduler::{ScheduleTick, Scheduler};
    use crate::state_machine::StateMachine;
    use crate::{NepModule, NepOutcome, NepPacket, NepRuntime};
    use rr_infra_dna::{
        ApeHookpoint, AuthorityLevel, HookAuthorityClass, HookpointId, NepKind, NepManifest,
    };

    struct TestScheduler(u64);

    impl Scheduler for TestScheduler {
        fn schedule(&mut self, _event: KernelEvent) -> ScheduleTick {
            self.0 = self.0.wrapping_add(1);
            ScheduleTick(self.0)
        }

        fn next_tick(&mut self) -> ScheduleTick {
            self.0 = self.0.wrapping_add(1);
            ScheduleTick(self.0)
        }
    }

    struct TestStateMachine {
        stages: [PipelineStage; 5],
        idx: usize,
        current: PipelineStage,
        state: ExecState,
    }

    impl TestStateMachine {
        fn new(stages: [PipelineStage; 5]) -> Self {
            let current = stages[0];
            Self {
                stages,
                idx: 0,
                current,
                state: ExecState::EventReceived,
            }
        }
    }

    impl StateMachine for TestStateMachine {
        fn transition(&mut self, _event: KernelEvent) -> ExecState {
            if self.idx < self.stages.len() {
                self.current = self.stages[self.idx];
                self.idx += 1;
            }
            self.state = ExecState::EventReceived;
            self.state
        }

        fn stage(&self) -> PipelineStage {
            self.current
        }

        fn state(&self) -> ExecState {
            self.state
        }
    }

    struct TestHookBus;

    impl HookBus for TestHookBus {
        fn run_pre_authority(&self, _ctx: &mut HookContext) -> HookResult {
            HookResult::Continue
        }
        fn run_post_authority(&self, _ctx: &mut HookContext) -> HookResult {
            HookResult::Continue
        }
        fn run_pre_governance(&self, _ctx: &mut HookContext) -> HookResult {
            HookResult::Continue
        }
        fn run_post_governance(&self, _ctx: &mut HookContext) -> HookResult {
            HookResult::Continue
        }
        fn run_pre_execution(&self, _ctx: &mut HookContext) -> HookResult {
            HookResult::Continue
        }
        fn run_post_execution(&self, _ctx: &mut HookContext) -> HookResult {
            HookResult::Continue
        }
        fn run_pre_commit(&self, _ctx: &mut HookContext) -> HookResult {
            HookResult::Continue
        }
        fn run_post_commit(&self, _ctx: &mut HookContext) -> HookResult {
            HookResult::Continue
        }
    }

    struct TestMemory;

    impl MemoryBoundary for TestMemory {
        fn allow(&self) -> bool {
            true
        }
    }

    struct TestArm;

    impl ArmManager for TestArm {
        fn authorize(&self, _action: Action) -> AuthorityVerdict {
            AuthorityVerdict(1)
        }
    }

    struct TestRcm;

    impl RcmResolver for TestRcm {
        fn resolve(&self, _ctx: ContractContext) -> RuleResolution {
            RuleResolution(1)
        }
    }

    struct TestAcm;

    impl AcmConsensus for TestAcm {
        fn decide(&self, _ctx: AcmContext) -> ConsensusDecision {
            ConsensusDecision::Approve
        }
    }

    struct TestBca;

    impl BcaAttestor for TestBca {
        type Input = (alloc::string::String, alloc::string::String);
        type Record = BcaRecord;
        type Error = ();

        fn attest(&self, _input: Self::Input) -> Result<Self::Record, Self::Error> {
            Ok(BcaRecord {
                snapshot_hash: alloc::string::String::new(),
                merkle_root: alloc::string::String::new(),
                timestamp: 0,
                executor: alloc::string::String::from("test"),
                signature: alloc::vec::Vec::new(),
            })
        }

        fn verify(&self, _record: &Self::Record) -> Result<bool, Self::Error> {
            Ok(true)
        }
    }

    struct TestRsm;

    impl RsmPlanner for TestRsm {
        fn plan(&self, _ctx: StrategyContext) -> ExecutionPlan {
            ExecutionPlan {
                plan_id: 0,
                nodes: Vec::new(),
            }
        }
    }

    struct RejectOnPolicy;

    impl NepModule for RejectOnPolicy {
        fn manifest(&self) -> NepManifest {
            NepManifest {
                nep_id: "hok.reject.policy.v1",
                kind: NepKind::Hok,
                min_authority: AuthorityLevel::L4Ext,
                required_class: HookAuthorityClass::A3Critical,
                deterministic: true,
            }
        }

        fn execute(&self, _packet: &mut NepPacket) -> NepOutcome {
            NepOutcome::Reject
        }
    }

    const EXPECTED_FLAGS: [u32; 5] = [
        FLAG_STAGE_AUTHORITY,
        FLAG_STAGE_GOVERNANCE,
        FLAG_STAGE_EXECUTE,
        FLAG_STAGE_STRATEGY,
        FLAG_STAGE_EVIDENCE,
    ];

    #[derive(Clone)]
    struct OrderHrh {
        calls: Arc<spin::Mutex<u32>>,
    }

    impl OrderHrh {
        fn new() -> Self {
            Self {
                calls: Arc::new(spin::Mutex::new(0)),
            }
        }

        fn call_count(&self) -> u32 {
            *self.calls.lock()
        }
    }

    impl HrhRegistry for OrderHrh {
        fn admit(&self, payload: &HookPayload) -> HookVerdict {
            let mut calls = self.calls.lock();
            let idx = *calls as usize;
            *calls = calls.saturating_add(1);
            assert!(idx < EXPECTED_FLAGS.len());
            assert_eq!(payload.flags, EXPECTED_FLAGS[idx]);
            HookVerdict::Permit
        }
    }

    struct RejectAuthorityHrh;

    impl HrhRegistry for RejectAuthorityHrh {
        fn admit(&self, payload: &HookPayload) -> HookVerdict {
            if payload.flags == FLAG_STAGE_AUTHORITY {
                return HookVerdict::Reject(HookRejection { code: 1 });
            }
            HookVerdict::Permit
        }
    }

    struct ViolationAuthorityHrh;

    impl HrhRegistry for ViolationAuthorityHrh {
        fn admit(&self, payload: &HookPayload) -> HookVerdict {
            if payload.flags == FLAG_STAGE_AUTHORITY {
                return HookVerdict::Violation(HookViolation { code: 1 });
            }
            HookVerdict::Permit
        }
    }

    fn build_runtime<HR: HrhRegistry>(
        hrh: HR,
        stages: [PipelineStage; 5],
    ) -> RoydaRuntime<
        TestScheduler,
        TestStateMachine,
        HR,
        TestHookBus,
        TestMemory,
        TestArm,
        TestRcm,
        TestAcm,
        TestBca,
        TestRsm,
    > {
        RoydaRuntime::boot(
            RuntimeConfig,
            TestScheduler(0),
            TestStateMachine::new(stages),
            hrh,
            TestHookBus,
            TestMemory,
            TestArm,
            TestRcm,
            TestAcm,
            TestBca,
            TestRsm,
        )
    }

    #[test]
    fn hrh_stage_gating_sequence() {
        let hrh = OrderHrh::new();
        let mut runtime = build_runtime(
            hrh.clone(),
            [
                PipelineStage::Authority,
                PipelineStage::Governance,
                PipelineStage::RealityFlow,
                PipelineStage::Strategy,
                PipelineStage::Evidence,
            ],
        );

        let event = KernelEvent {
            id: KernelEventId(1),
        };

        for _ in 0..EXPECTED_FLAGS.len() {
            runtime.step(event);
        }

        assert_eq!(hrh.call_count() as usize, EXPECTED_FLAGS.len());
    }

    #[test]
    fn hrh_reject_maps_to_authority_reject() {
        let mut runtime = build_runtime(
            RejectAuthorityHrh,
            [
                PipelineStage::Authority,
                PipelineStage::Governance,
                PipelineStage::RealityFlow,
                PipelineStage::Strategy,
                PipelineStage::Evidence,
            ],
        );

        let event = KernelEvent {
            id: KernelEventId(2),
        };

        let result = runtime.step(event);
        assert_eq!(result, ExecState::AuthorityRejected);
    }

    #[test]
    fn hrh_violation_aborts_execution() {
        let mut runtime = build_runtime(
            ViolationAuthorityHrh,
            [
                PipelineStage::Authority,
                PipelineStage::Governance,
                PipelineStage::RealityFlow,
                PipelineStage::Strategy,
                PipelineStage::Evidence,
            ],
        );

        let event = KernelEvent {
            id: KernelEventId(3),
        };

        let result = runtime.step(event);
        assert_eq!(result, ExecState::ExecutionAborted);
    }

    #[test]
    fn step_with_particles_maps_reject_to_stage_state() {
        let hrh = OrderHrh::new();
        let mut runtime = build_runtime(
            hrh.clone(),
            [
                PipelineStage::Authority,
                PipelineStage::Governance,
                PipelineStage::RealityFlow,
                PipelineStage::Strategy,
                PipelineStage::Evidence,
            ],
        );

        let nep = NepRuntime::new();
        nep.register_module(alloc::boxed::Box::new(RejectOnPolicy));
        nep.bind(
            HookpointId::Ape(ApeHookpoint::Policy),
            "hok.reject.policy.v1",
            120,
            HookAuthorityClass::A3Critical,
        )
        .unwrap();

        let mut packet = NepPacket::new(alloc::vec![], AuthorityLevel::L4Ext);
        let result = runtime.step_with_particles(
            KernelEvent { id: KernelEventId(4) },
            &nep,
            &mut packet,
        );
        assert_eq!(result, ExecState::AuthorityRejected);
    }
}
