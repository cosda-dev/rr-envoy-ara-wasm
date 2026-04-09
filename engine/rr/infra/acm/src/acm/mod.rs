//! ACM hook dispatcher + verdict aggregation.

use crate::core::AcmContext;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookDecision {
    Allow,
    Deny,
    Modify,
    Observe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcmVerdict {
    Proceed,
    Block,
    Modify,
}

pub trait HookDispatcher {
    fn dispatch(&self, ctx: &AcmContext) -> HookDecision;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct PassthroughDispatcher;

impl HookDispatcher for PassthroughDispatcher {
    fn dispatch(&self, _ctx: &AcmContext) -> HookDecision {
        HookDecision::Allow
    }
}

pub fn aggregate_decision(decision: HookDecision) -> AcmVerdict {
    match decision {
        HookDecision::Allow | HookDecision::Observe => AcmVerdict::Proceed,
        HookDecision::Modify => AcmVerdict::Modify,
        HookDecision::Deny => AcmVerdict::Block,
    }
}
