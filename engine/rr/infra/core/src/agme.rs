//! AGME — IME-scoped constitutional gate for rr-infra-core.
//!
//! Important boundary:
//! - This module validates IME requests only.
//! - It must not mutate or intercept other execution components.
//! - Runtime enforcement remains in authority/RC layers; AGME here is policy check.

use rr_infra_dna::{
    canonical_ime_spec, validate_ime_claim, AgmeImeViolation, AuthorityLevel, ImeCode,
    ImeExecutionClaim, ImeSpec, SealCeiling,
};

/// Legacy trait for ME declarations.
pub trait AgmeEngine: Send + Sync {
    fn engine_id(&self) -> &'static str;
    fn authority_level(&self) -> u8;
    fn seal_ceiling(&self) -> u8;
    fn _nkc_conformance_check(&self) -> bool;
}

/// AGME request envelope for IME planning path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImePolicyIntent {
    pub ime: ImeCode,
    pub caller_level: AuthorityLevel,
    pub requested_level: AuthorityLevel,
    pub requested_seal: SealCeiling,
}

impl From<ImePolicyIntent> for ImeExecutionClaim {
    fn from(value: ImePolicyIntent) -> Self {
        Self {
            ime: value.ime,
            caller_level: value.caller_level,
            requested_level: value.requested_level,
            requested_seal: value.requested_seal,
        }
    }
}

/// AGME checker for IME.
pub struct AgmeImePolicy;

impl AgmeImePolicy {
    #[inline]
    pub fn canonical(ime: ImeCode) -> ImeSpec {
        canonical_ime_spec(ime)
    }

    #[inline]
    pub fn validate(intent: ImePolicyIntent) -> Result<ImeSpec, AgmeImeViolation> {
        validate_ime_claim(intent.into())
    }

    #[inline]
    pub fn parse_ime(code: &str) -> Option<ImeCode> {
        ImeCode::from_str(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_accepts_non_escalating_ime_claim() {
        let verdict = AgmeImePolicy::validate(ImePolicyIntent {
            ime: ImeCode::K,
            caller_level: AuthorityLevel::L1Hace,
            requested_level: AuthorityLevel::L1Hace,
            requested_seal: SealCeiling::Core,
        });
        assert!(verdict.is_ok());
    }

    #[test]
    fn policy_rejects_escalating_claim() {
        let verdict = AgmeImePolicy::validate(ImePolicyIntent {
            ime: ImeCode::U,
            caller_level: AuthorityLevel::L3Partner,
            requested_level: AuthorityLevel::L1Hace,
            requested_seal: SealCeiling::Mod,
        });
        assert_eq!(verdict, Err(AgmeImeViolation::AuthorityMonotonicity));
    }
}
