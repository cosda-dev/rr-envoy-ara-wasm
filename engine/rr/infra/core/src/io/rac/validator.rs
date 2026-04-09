//! RAC envelope validator (no_std, deterministic checks).

use super::core::RacEnvelope;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RacValidationError {
    InvalidVersion,
    EmptyPayload,
    EmptyDimSnapshot,
    EmptyAraToken,
    EmptySignature,
    ZeroFuelLimit,
    ZeroTimeout,
    ZeroTrustScore,
}

pub trait RacValidator {
    fn validate(&self, env: &RacEnvelope) -> Result<(), RacValidationError>;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BasicRacValidator;

impl RacValidator for BasicRacValidator {
    fn validate(&self, env: &RacEnvelope) -> Result<(), RacValidationError> {
        if env.header.version == 0 {
            return Err(RacValidationError::InvalidVersion);
        }
        if env.payload.is_empty() {
            return Err(RacValidationError::EmptyPayload);
        }
        if env.context.dim_snapshot.is_empty() {
            return Err(RacValidationError::EmptyDimSnapshot);
        }
        if env.authority.ara_token.is_empty() {
            return Err(RacValidationError::EmptyAraToken);
        }
        if env.authority.signature.is_empty() {
            return Err(RacValidationError::EmptySignature);
        }
        if env.resource.fuel_limit == 0 {
            return Err(RacValidationError::ZeroFuelLimit);
        }
        if env.resource.timeout_ms == 0 {
            return Err(RacValidationError::ZeroTimeout);
        }
        if env.authority.trust_score == 0 {
            return Err(RacValidationError::ZeroTrustScore);
        }
        Ok(())
    }
}
