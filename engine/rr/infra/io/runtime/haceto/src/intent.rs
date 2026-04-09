//! Intent schema (stub) for RR intake.
//! NOTE: JSON/serde mapping requires std/alloc feature and is intentionally
//! deferred in this no_std crate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntentAction {
    ActivateSurface,
    VerifyIdentity,
}

#[derive(Debug, Clone, Copy)]
pub struct IntentBundle<'a> {
    pub intent: IntentAction,
    pub target: &'a str,
    pub authority: &'a str,
    pub context_json: &'a str,
}
