//! Trust evaluation for ACM decisions.

use crate::core::AcmContext;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustVerdict {
    Allow,
    Deny,
}

pub trait TrustEvaluator {
    fn evaluate(&self, ctx: &AcmContext) -> TrustVerdict;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct PassthroughTrust;

impl TrustEvaluator for PassthroughTrust {
    fn evaluate(&self, _ctx: &AcmContext) -> TrustVerdict {
        TrustVerdict::Allow
    }
}
