//! Minimal no_std-safe execution facade example.

use crate::{authority, handler, intent, scheduler, task};
use crate::facade::{ExecutionFacade, HasIntentHandler};

/// Stub runtime implementing ExecutionFacade with in-memory state.
#[derive(Debug, Clone)]
pub struct StubRuntime {
    handler: handler::IntentHandler,
    last_task: Option<task::TaskId>,
    last_tick: scheduler::Tick,
    last_scope: authority::AuthorityScope,
    last_token: authority::CapabilityToken,
    next_reg: u64,
}

impl StubRuntime {
    pub const fn new() -> Self {
        Self {
            handler: handler::IntentHandler::new(),
            last_task: None,
            last_tick: scheduler::Tick(0),
            last_scope: authority::AuthorityScope(0),
            last_token: authority::CapabilityToken([0; 32]),
            next_reg: 0,
        }
    }

    /// Example: execute a minimal intent bundle.
    pub fn example_execute(&self) -> Result<&'static str, &'static str> {
        let bundle = intent::IntentBundle {
            intent: intent::IntentAction::ActivateSurface,
            target: "rada:are",
            authority: "local",
            context_json: "{}",
        };

        self.execute_intent(bundle)
    }
}

impl HasIntentHandler for StubRuntime {
    fn intent_handler(&self) -> &handler::IntentHandler {
        &self.handler
    }
}

impl scheduler::Scheduler for StubRuntime {
    fn register(&mut self, task: task::TaskId, _priority: task::Priority) {
        self.last_task = Some(task);
    }

    fn wake(&mut self, _key: scheduler::WakeKey) {
        // No-op stub.
    }

    fn next(&mut self) -> Option<task::TaskId> {
        self.last_task.take()
    }

    fn tick(&mut self, now: scheduler::Tick) {
        self.last_tick = now;
    }
}

impl authority::AuthorityRegistrar for StubRuntime {
    fn register(
        &mut self,
        scope: authority::AuthorityScope,
        token: authority::CapabilityToken,
    ) -> authority::RegistrationId {
        self.last_scope = scope;
        self.last_token = token;
        self.next_reg = self.next_reg.wrapping_add(1);
        authority::RegistrationId(self.next_reg)
    }

    fn revoke(&mut self, _reg: authority::RegistrationId) {
        // No-op stub.
    }

    fn check(&self, scope: authority::AuthorityScope, token: authority::CapabilityToken) -> bool {
        scope == self.last_scope && token == self.last_token
    }
}

impl ExecutionFacade for StubRuntime {}

use crate::runtime::RuntimeLoop;
use crate::runtime_stub::{FixedQueueScheduler, FixedTaskRegistry};

/// Example: deterministic tick loop stub.
pub fn example_runtime_step() -> Option<task::TaskId> {
    let scheduler = FixedQueueScheduler::<8>::new();
    let registry = FixedTaskRegistry::<8>::new();
    let mut runtime = RuntimeLoop::new(scheduler, registry);

    // Register a single task.
    let spec = task::TaskSpec {
        aid: task::ActorId(1),
        dim_snapshot: task::DimSnapshotRef(1),
        authority_scope: task::ScopeMask(0x1),
        energy_budget: task::EnergyUnits(100),
        priority: task::Priority::Normal,
        weight: scheduler::AscWeight(10),
    };

    let id = runtime.registry_mut().register(spec);
    runtime.scheduler_mut().register(id, task::Priority::Normal);
    runtime.step()
}

/// Example: weighted round-robin over 10 ticks.
pub fn example_weighted_round_robin() -> [Option<task::TaskId>; 10] {
    let mut scheduler = scheduler::WeightRoundRobinScheduler::<8>::new();
    let mut out = [None; 10];

    let high = task::TaskId(1);
    let low = task::TaskId(2);

    scheduler.register_weighted(high, task::Priority::High, scheduler::AscWeight(5));
    scheduler.register_weighted(low, task::Priority::Low, scheduler::AscWeight(1));

    for idx in 0..10 {
        out[idx] = scheduler.next();
    }

    out
}
