//! GhookStub — T18: Governance hook actor
//! Canonical: Continue unless payload contains 0xFF (policy violation).
//! ERA5: Replace with real policy engine (RC frame parser) in P5.
extern crate alloc;

use crate::hbus::traits::{CoreHook, HookBudget, HookContext, HookResult, HookTypeTag};
use crate::hrh::types::HookViolation;

/// GhookStub: passes all payloads EXCEPT those containing 0xFF.
/// 0xFF = canonical "policy violation" marker in stub context.
pub struct GhookStub {
    pub id: u64,
}

impl GhookStub {
    pub const fn new(id: u64) -> Self { Self { id } }
}

impl CoreHook for GhookStub {
    fn hook_type(&self) -> HookTypeTag { HookTypeTag::Ghook }
    fn priority(&self)  -> u8          { 1 }
    fn weight(&self)    -> u16         { 200 } // governance = high weight

    fn is_authorized(&self, _ctx: &HookContext) -> bool { true }

    fn on_trigger(&self, ctx: &mut HookContext) -> HookResult {
        // FIX: Temporary stub logic — real RC policy engine in P5
        if ctx.payload.contains(&0xFF) {
            // 0xFF = policy violation signal
            return HookResult::Abort(HookViolation { code: 403 });
        }
        HookResult::Continue
    }
}