//! PEG — Policy Execution Gate (no_std).
//!
//! Purpose: enforce policy before execution. Must be deterministic.

/// Minimal gate verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PegDecision {
    Allow,
    Deny,
}

/// Minimal policy context (authority + scope hash).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PegContext {
    pub authority_level: u8,
    pub scope_hash: [u8; 32],
}

/// PEG trait — deterministic gate decision.
pub trait PegGate {
    type Context;

    fn decide(&self, ctx: &Self::Context) -> PegDecision;

    /// Optional default implementation for standard context.
    fn decide_std(&self, _ctx: &PegContext) -> PegDecision {
        PegDecision::Deny
    }
}
