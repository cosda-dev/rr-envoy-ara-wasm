// [CANON] Verified by Sodina - Era 5.
//
// Source taxonomy:
// - ha:/k/engine/infra/core/rac/r/rac-error-taxonomy.ail

use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RacErrorCode {
    InvalidEnvelope,
    SignatureInvalid,
    ProfileInvalid,
    AuthorityExpansion,
    FederationInvalid,
    FeeMismatch,
    ReplayDetected,
    Timeout,
}

impl RacErrorCode {
    pub fn as_str(&self) -> &'static str {
        match self {
            RacErrorCode::InvalidEnvelope => "INVALID_ENVELOPE",
            RacErrorCode::SignatureInvalid => "SIGNATURE_INVALID",
            RacErrorCode::ProfileInvalid => "PROFILE_INVALID",
            RacErrorCode::AuthorityExpansion => "AUTHORITY_EXPANSION",
            RacErrorCode::FederationInvalid => "FEDERATION_INVALID",
            RacErrorCode::FeeMismatch => "FEE_MISMATCH",
            RacErrorCode::ReplayDetected => "REPLAY_DETECTED",
            RacErrorCode::Timeout => "TIMEOUT",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RacError {
    pub code: RacErrorCode,
}

impl RacError {
    pub const fn new(code: RacErrorCode) -> Self {
        Self { code }
    }
}

impl fmt::Display for RacError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code.as_str())
    }
}

