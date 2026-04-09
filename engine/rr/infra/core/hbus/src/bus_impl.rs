extern crate alloc;

use super::registry::HookRegistry;
use super::traits::{CoreHook, HookBus, HookContext, HookResult, HookTypeTag};
use alloc::boxed::Box;
use spin::RwLock;

pub struct HookBusImpl {
    registry: RwLock<HookRegistry>,
}

impl HookBusImpl {
    pub fn new() -> Self {
        Self {
            registry: RwLock::new(HookRegistry::new()),
        }
    }

    pub fn register(&self, hook: Box<dyn CoreHook>) {
        self.registry.write().register(hook);
    }

    pub fn clear(&self) {
        self.registry.write().deregister_all();
    }

    pub fn len(&self) -> usize {
        self.registry.read().len()
    }

    /// Execute all hooks in GAKES v2 order: G→A→X→K→H→E→S→RC→AR with circuit breaker.
    /// Uses for_each_ordered to avoid lifetime issue with Vec<&Box>.
    fn run_stage(&self, ctx: &mut HookContext) -> HookResult {
        let reg = self.registry.read();

        if reg.is_empty() {
            return HookResult::Continue;
        }

        let mut result = HookResult::Continue;
        let mut stop = false;

        reg.for_each_ordered(|hook| {
            if stop {
                return false;
            }

            // Khook: skip if no soul_context
            if hook.hook_type() == HookTypeTag::Khook && ctx.soul_context.is_none() {
                return true; // continue iteration
            }

            // Auth gate (Shook bypasses — UI-only)
            if hook.hook_type() != HookTypeTag::Shook && !hook.is_authorized(ctx) {
                if hook.hook_type().can_abort() {
                    result = HookResult::Rejected(crate::hrh::types::HookRejection { code: 403 });
                    stop = true;
                }
                return !stop;
            }

            match hook.on_trigger(ctx) {
                HookResult::Continue => {}
                HookResult::UpdatePayload(p) => {
                    ctx.payload = p;
                }
                HookResult::Abort(v) => {
                    if hook.hook_type().can_abort() {
                        result = HookResult::Abort(v);
                        stop = true;
                    }
                }
                HookResult::Rejected(r) => {
                    if hook.hook_type().can_abort() {
                        result = HookResult::Rejected(r);
                        stop = true;
                    }
                }
                HookResult::Success => {
                    result = HookResult::Success;
                    stop = true;
                }
            }

            !stop // return false to stop iteration
        });

        result
    }
}

impl HookBus for HookBusImpl {
    fn run_pre_authority(&self, ctx: &mut HookContext) -> HookResult {
        self.run_stage(ctx)
    }
    fn run_post_authority(&self, ctx: &mut HookContext) -> HookResult {
        self.run_stage(ctx)
    }
    fn run_pre_governance(&self, ctx: &mut HookContext) -> HookResult {
        self.run_stage(ctx)
    }
    fn run_post_governance(&self, ctx: &mut HookContext) -> HookResult {
        self.run_stage(ctx)
    }
    fn run_pre_execution(&self, ctx: &mut HookContext) -> HookResult {
        self.run_stage(ctx)
    }
    fn run_post_execution(&self, ctx: &mut HookContext) -> HookResult {
        self.run_stage(ctx)
    }
    fn run_pre_commit(&self, ctx: &mut HookContext) -> HookResult {
        self.run_stage(ctx)
    }
    fn run_post_commit(&self, ctx: &mut HookContext) -> HookResult {
        self.run_stage(ctx)
    }
}