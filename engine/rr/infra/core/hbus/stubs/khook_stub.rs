//! KhookStub — T21: Knowledge hook actor
//! Canonical: transform payload via XOR if soul_context present.
//! NO abort — can only Continue or UpdatePayload.
//! Skipped automatically by chain when soul_context.is_none().
//! ERA5: Replace with real Soul-based inference in P5.
extern crate alloc;
use alloc::vec::Vec;

use crate::hbus::traits::{CoreHook, HookBudget, HookContext, HookResult, HookTypeTag};

pub struct KhookStub { pub id: u64, pub xor_key: u8 }

impl KhookStub {
    pub const fn new(id: u64) -> Self { Self { id, xor_key: 0xAA } }
    pub const fn with_key(id: u64, key: u8) -> Self { Self { id, xor_key: key } }
}

impl CoreHook for KhookStub {
    fn hook_type(&self) -> HookTypeTag { HookTypeTag::Khook }
    fn priority(&self)  -> u8          { 1 }
    fn weight(&self)    -> u16         { 100 }

    fn is_authorized(&self, _ctx: &HookContext) -> bool { true }

    fn on_trigger(&self, ctx: &mut HookContext) -> HookResult {
        // Chain guarantees soul_context.is_some() before calling Khook
        // But double-check defensively
        if ctx.soul_context.is_none() {
            return HookResult::Continue; // skip silently
        }

        // FIX: Temporary stub — XOR transform simulates knowledge enrichment
        let transformed: Vec<u8> = ctx.payload.iter()
            .map(|&b| b ^ self.xor_key)
            .collect();
        HookResult::UpdatePayload(transformed)
    }
}