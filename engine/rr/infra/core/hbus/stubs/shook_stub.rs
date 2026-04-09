//! ShookStub — T23b: Surface hook actor (UI/AVS — NO abort, bypass auth)
//! Canonical: observe-only, never mutates payload, never aborts.
//! STRICTLY read-only. Any attempt to abort is silently dropped by chain.
//! ERA5: Replace with real AVS event emission in P5.

use crate::hbus::traits::{CoreHook, HookBudget, HookContext, HookResult, HookTypeTag};

pub struct ShookStub { pub id: u64 }

impl ShookStub {
    pub const fn new(id: u64) -> Self { Self { id } }
}

impl CoreHook for ShookStub {
    fn hook_type(&self) -> HookTypeTag { HookTypeTag::Shook }
    fn priority(&self)  -> u8          { 2 } // DEFERRED
    fn weight(&self)    -> u16         { 50 }
    fn is_authorized(&self, _: &HookContext) -> bool { true }

    fn on_trigger(&self, _ctx: &mut HookContext) -> HookResult {
        // FIX: Temporary stub — real AVS event bus emission in P5
        // Shook NEVER modifies payload and NEVER aborts
        HookResult::Continue
    }
}