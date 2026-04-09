//! XhookStub — T20: Examination hook (Immune System)
//! Canonical: MUST escalate anomaly → Violation (not Rejection).
//! "Immune System" — detects exploitation/anomaly, forces chain halt.
//! T31: Determinism check — validates hook_id sequence integrity.
//! ERA5: Replace with real exploit detection / anomaly ML in P5.

use crate::hbus::traits::{CoreHook, HookBudget, HookContext, HookResult, HookTypeTag};
use crate::hrh::types::HookViolation;

/// Anomaly signal bytes (canonical stub markers)
pub const ANOMALY_BYTE:   u8 = 0xFE; // 0xFE = anomaly detected
pub const EXPLOIT_PREFIX: &[u8] = b"\x00\x01\x02"; // fake exploit pattern

pub struct XhookStub {
    pub id:              u64,
    pub expected_seq_id: Option<u64>, // T31: determinism check
}

impl XhookStub {
    pub const fn new(id: u64) -> Self { Self { id, expected_seq_id: None } }
    pub const fn with_seq(id: u64, expected: u64) -> Self {
        Self { id, expected_seq_id: Some(expected) }
    }
}

impl CoreHook for XhookStub {
    fn hook_type(&self) -> HookTypeTag { HookTypeTag::Xhook }
    fn priority(&self)  -> u8          { 0 } // CRITICAL — runs early
    fn weight(&self)    -> u16         { 200 }

    fn is_authorized(&self, _ctx: &HookContext) -> bool { true }

    fn on_trigger(&self, ctx: &mut HookContext) -> HookResult {
        // FIX: Temporary stub — real anomaly/exploit detection in P5

        // T31: Determinism check — hook_id sequence integrity
        if let Some(expected) = self.expected_seq_id {
            if self.id != expected {
                // Sequence mismatch = non-deterministic execution detected
                return HookResult::Abort(HookViolation { code: 451 }); // 451 = seq_mismatch
            }
        }

        // Anomaly detection: 0xFE byte in payload = security signal
        if ctx.payload.contains(&ANOMALY_BYTE) {
            // IMMUNE SYSTEM: escalate to Violation (not Rejection)
            // Violation = chain MUST stop immediately, no recovery
            return HookResult::Abort(HookViolation { code: 418 }); // 418 = anomaly_detected
        }

        // Exploit pattern check
        if ctx.payload.starts_with(EXPLOIT_PREFIX) {
            return HookResult::Abort(HookViolation { code: 419 }); // 419 = exploit_pattern
        }

        HookResult::Continue
    }
}