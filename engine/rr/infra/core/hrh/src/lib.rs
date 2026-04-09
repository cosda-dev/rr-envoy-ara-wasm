//! hrh — Hook Resolution Hub
//! Canonical registry for hook admit/verdict (GAKES ordering).
//! This is HR generic param in RoydaRuntime<S,M,HR,H,...>.
//! Does NOT execute hooks — only admits/rejects via dispatch_chain.

extern crate alloc;

pub mod types;
pub mod manager;

#[cfg(feature = "hrh_simple")]
pub mod hrh_simple;

// ── Canonical re-exports ─────────────────────────────────────────────
pub use types::{
    HookType, HookId, HookVerdict, HookRejection, HookViolation,
    HookPayload, HookEntry, RegisteredHook,
    FLAG_STAGE_AUTHORITY, FLAG_STAGE_EVIDENCE,
    FLAG_STAGE_EXECUTE, FLAG_STAGE_GOVERNANCE, FLAG_STAGE_STRATEGY,
};
pub use manager::HrhManager;

// ── HrhRegistry trait ────────────────────────────────────────────────
/// HR generic param in RoydaRuntime. Only admits/rejects — never executes.
pub trait HrhRegistry {
    fn admit(&self, payload: &types::HookPayload) -> types::HookVerdict;
}

impl HrhRegistry for HrhManager {
    fn admit(&self, payload: &types::HookPayload) -> types::HookVerdict {
        self.dispatch_chain(payload)
    }
}

/// Stub: permits all payloads. Use in tests or no-hook configs.
pub struct AllowAllHrh;

impl HrhRegistry for AllowAllHrh {
    fn admit(&self, _payload: &types::HookPayload) -> types::HookVerdict {
        types::HookVerdict::Permit
    }
}
