//! src/hrh — bridge module
//! Re-exports everything from the canonical hrh crate (core/hrh/src/).
//! runtime.rs continues to import via `crate::hrh::*` unchanged.
//! When hrh becomes a standalone crate, update Cargo.toml + remove this bridge.

extern crate alloc;

// Forward to canonical implementation
// Note: until hrh/ has its own Cargo.toml, we inline the canonical here.
pub mod manager;
pub mod types;

pub use manager::{HookDispatchEvent, HrhDispatchReport, HrhManager};
pub use types::{
    HookEntry, HookId, HookIpoFrame, HookIpoInput, HookIpoOutput, HookIpoProcess, HookPayload, HookRejection,
    HookStage, HookType, HookVerdict, HookViolation, RegisteredHook, FLAG_STAGE_AUTHORITY, FLAG_STAGE_EVIDENCE,
    FLAG_STAGE_EXECUTE, FLAG_STAGE_GOVERNANCE, FLAG_STAGE_STRATEGY,
};

/// HR generic param in RoydaRuntime — admit/reject only, never executes.
pub trait HrhRegistry {
    fn admit(&self, payload: &HookPayload) -> HookVerdict;
}

impl HrhRegistry for HrhManager {
    fn admit(&self, payload: &HookPayload) -> HookVerdict {
        self.dispatch_chain(payload)
    }
}

/// Stub: permits all. Use in tests or no-hook configs.
pub struct AllowAllHrh;

impl HrhRegistry for AllowAllHrh {
    fn admit(&self, _payload: &HookPayload) -> HookVerdict {
        HookVerdict::Permit
    }
}
