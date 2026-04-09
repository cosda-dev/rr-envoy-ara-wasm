//! AhookStub — T19: Authority hook actor (Rust ONLY — deterministic)
//! Canonical: Verify actor has authority bit set in flags.
//! Rust ONLY — no WASM, no async. Authority is synchronous and deterministic.
//! ERA5: Replace with real ARA64 bitmask check in P5.

use crate::hbus::traits::{CoreHook, HookBudget, HookContext, HookResult, HookTypeTag};
use crate::hrh::types::HookRejection;

pub const AUTHORITY_BIT: u32 = 1 << 31; // bit 31 = authority flag in ctx.flags

/// AhookStub: checks ctx.flags for AUTHORITY_BIT.
/// If bit absent → Rejected(401). Does NOT abort — Rejection stops chain via can_abort.
pub struct AhookStub {
    pub id:             u64,
    pub required_flags: u32, // flags that MUST be set
}

impl AhookStub {
    pub const fn new(id: u64) -> Self {
        Self { id, required_flags: AUTHORITY_BIT }
    }
    pub const fn permissive(id: u64) -> Self {
        // Permissive: no flags required — always passes (test helper)
        Self { id, required_flags: 0 }
    }
}

impl CoreHook for AhookStub {
    fn hook_type(&self) -> HookTypeTag { HookTypeTag::Ahook }
    fn priority(&self)  -> u8          { 0 } // CRITICAL priority
    fn weight(&self)    -> u16         { 255 } // highest weight

    fn is_authorized(&self, _ctx: &HookContext) -> bool { true }

    fn on_trigger(&self, ctx: &mut HookContext) -> HookResult {
        // FIX: Temporary stub — real ARA64 check in P5
        if self.required_flags != 0 && (ctx.flags & self.required_flags) == 0 {
            return HookResult::Rejected(HookRejection { code: 401 });
        }
        HookResult::Continue
    }
}