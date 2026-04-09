extern crate alloc;

use super::traits::{
    CoreHook, HookBudget, HookContext, HookExecutionMeta, HookResult, HookTypeTag,
};
use crate::hrh::types::{HookRejection, HookViolation};
use crate::kernel::reality_clock::{BudgetCounter, VIOLATION_RESOURCE_EXCEEDED};
use alloc::boxed::Box;

// ── ChainTracer (T33 ZE injection) ──────────────────────────────────
pub trait ChainTracer {
    fn step_begin(&mut self, meta: &HookExecutionMeta, input_hash: u32) {
        let _ = (meta, input_hash);
    }
    fn step_commit(&mut self, meta: &HookExecutionMeta, output_hash: u32, result_tag: u8) {
        let _ = (meta, output_hash, result_tag);
    }
    fn chain_abort(&mut self, meta: &HookExecutionMeta, code: u32) {
        let _ = (meta, code);
    }
    fn chain_done(&mut self, final_hash: u32) {
        let _ = final_hash;
    }
}

pub struct NoopTracer;
impl ChainTracer for NoopTracer {}

/// djb2 payload fingerprint — no_std, no crypto dep
/// Replaced by BLAKE3 in P3/T45 when crypto crate wired.
pub fn payload_hash(data: &[u8]) -> u32 {
    let mut h: u32 = 5381;
    for &b in data {
        h = h.wrapping_mul(33).wrapping_add(b as u32);
    }
    h
}

/// T32: budget check stub — real clock deferred to P3/T41
fn check_budget(budget: &HookBudget) -> bool {
    let _ = budget; // UNLIMITED for now — non-zero noted for P3
    true
}

// ── GAKES v2 per-type rules ─────────────────────────────────────────
fn skip_on_no_soul(tag: HookTypeTag, ctx: &HookContext) -> bool {
    tag == HookTypeTag::Khook && ctx.soul_context.is_none()
}

fn bypass_auth(tag: HookTypeTag) -> bool {
    // Shook: UI surface — bypass auth, no abort
    tag == HookTypeTag::Shook
}

// ── HookChain ────────────────────────────────────────────────────────
pub struct HookChain<'a> {
    hooks: &'a [Box<dyn CoreHook>],
    budget: BudgetCounter, // T41: instruction budget
}

impl<'a> HookChain<'a> {
    pub fn new(hooks: &'a [Box<dyn CoreHook>]) -> Self {
        Self {
            hooks,
            budget: BudgetCounter::new(0),
        }
    }

    /// Convenience: no-op tracer
    pub fn execute(&self, ctx: &mut HookContext) -> HookResult {
        self.execute_traced(ctx, &mut NoopTracer)
    }

    /// T33: pluggable ZE tracer injection point
    pub fn execute_traced<T: ChainTracer>(
        &self,
        ctx: &mut HookContext,
        tracer: &mut T,
    ) -> HookResult {
        let mut order: u16 = 0;
        let mut running_hash = payload_hash(&ctx.payload);

        for hook in self.hooks {
            let hook_type = hook.hook_type();

            // ── Khook: skip if no soul_context (not an error) ────────
            if skip_on_no_soul(hook_type, ctx) {
                order += 1;
                continue;
            }

            let meta = HookExecutionMeta {
                hook_id: order as u64, // P3/T40: replace with stable FEH ID
                order,
                stage_flag: ctx.flags,
            };

            // ── T32: budget gate BEFORE execution ─────────────────────
            if !check_budget(&hook.budget()) {
                let v = HookViolation { code: 429 }; // ResourceExceeded
                tracer.chain_abort(&meta, 429);
                if hook_type.can_abort() {
                    return HookResult::Abort(v);
                }
                order += 1;
                continue;
            }

            // ── T33: ZE step begin ────────────────────────────────────
            tracer.step_begin(&meta, running_hash);

            // ── Auth gate (Shook bypasses) ─────────────────────────────
            if !bypass_auth(hook_type) && !hook.is_authorized(ctx) {
                tracer.step_commit(&meta, running_hash, 2); // rejected
                if hook_type.can_abort() {
                    return HookResult::Rejected(HookRejection { code: 403 });
                }
                order += 1;
                continue;
            }

            // ── Execute ───────────────────────────────────────────────
            let result = hook.on_trigger(ctx);
            let out_hash = payload_hash(&ctx.payload);

            let tag = match &result {
                HookResult::Continue => 0u8,
                HookResult::UpdatePayload(_) => 1,
                HookResult::Abort(_) => 3,
                HookResult::Rejected(_) => 2,
                HookResult::Success => 4,
            };
            tracer.step_commit(&meta, out_hash, tag);
            running_hash = out_hash;

            // ── Circuit breaker (GAKES v2 rules) ─────────────────────
            match result {
                HookResult::Continue => {}
                HookResult::UpdatePayload(p) => {
                    // Khook: only type that transforms payload without aborting
                    ctx.payload = p;
                }
                HookResult::Abort(v) => {
                    if hook_type.can_abort() {
                        tracer.chain_abort(&meta, v.code);
                        return HookResult::Abort(v);
                    }
                    // Khook/Shook: ignore abort signal — chain continues
                }
                HookResult::Rejected(r) => {
                    if hook_type.can_abort() {
                        return HookResult::Rejected(r);
                    }
                }
                HookResult::Success => {
                    tracer.chain_done(running_hash);
                    return HookResult::Success;
                }
            }

            order += 1;
        }

        tracer.chain_done(running_hash);
        HookResult::Continue
    }
}