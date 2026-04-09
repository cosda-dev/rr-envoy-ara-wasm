//! EhookStub — T23a: Economy hook actor (fee/reward metering)
//! Canonical: appends u32 fee to payload. Can abort if APA budget exceeded.
//! ERA5: Replace with real APA fee engine in P5.
extern crate alloc;
use alloc::vec::Vec;

use crate::hbus::traits::{CoreHook, HookBudget, HookContext, HookResult, HookTypeTag};
use crate::hrh::types::HookViolation;

pub struct EhookStub { pub id: u64, pub fee_units: u32, pub max_payload: usize }

impl EhookStub {
    pub const fn new(id: u64, fee: u32) -> Self {
        Self { id, fee_units: fee, max_payload: 8192 }
    }
}

impl CoreHook for EhookStub {
    fn hook_type(&self) -> HookTypeTag { HookTypeTag::Ehook }
    fn priority(&self)  -> u8          { 1 }
    fn weight(&self)    -> u16         { 80 }
    fn is_authorized(&self, _: &HookContext) -> bool { true }

    fn on_trigger(&self, ctx: &mut HookContext) -> HookResult {
        // FIX: Temporary stub — real APA fee engine in P5
        if ctx.payload.len() > self.max_payload {
            return HookResult::Abort(HookViolation { code: 402 }); // 402 = budget_exceeded
        }
        // Append fee as 4 LE bytes (proto-APA stamp)
        let mut p = ctx.payload.clone();
        p.extend_from_slice(&self.fee_units.to_le_bytes());
        HookResult::UpdatePayload(p)
    }
}