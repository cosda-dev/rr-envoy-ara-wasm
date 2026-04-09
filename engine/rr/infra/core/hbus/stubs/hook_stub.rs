//! HookStub — T22: General execution hook
//! Canonical: passes through, optionally appends a tag byte to payload.
//! ERA5: Replace with real APE execution logic in P5.
extern crate alloc;
use alloc::vec::Vec;

use crate::hbus::traits::{CoreHook, HookBudget, HookContext, HookResult, HookTypeTag};

pub struct HookStub { pub id: u64, pub tag: Option<u8> }

impl HookStub {
    pub const fn pass(id: u64)         -> Self { Self { id, tag: None } }
    pub const fn tagging(id: u64, t: u8) -> Self { Self { id, tag: Some(t) } }
}

impl CoreHook for HookStub {
    fn hook_type(&self) -> HookTypeTag { HookTypeTag::Hook }
    fn priority(&self)  -> u8          { 1 }
    fn weight(&self)    -> u16         { 100 }
    fn is_authorized(&self, _: &HookContext) -> bool { true }

    fn on_trigger(&self, ctx: &mut HookContext) -> HookResult {
        if let Some(t) = self.tag {
            let mut p = ctx.payload.clone();
            p.push(t);
            return HookResult::UpdatePayload(p);
        }
        HookResult::Continue
    }
}