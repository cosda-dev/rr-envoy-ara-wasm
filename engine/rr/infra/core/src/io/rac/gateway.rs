//! RAC gateway — validation + signature + handler bridge.

use super::core::{RacEnvelope, RacResponse, RacResultCode};
use super::signer::RacSigner;
use super::validator::RacValidator;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RacGatewayError {
    ValidationRejected,
    SignatureRejected,
    HandlerFailed,
}

pub trait RacGatewayHandler {
    fn handle(&self, env: &RacEnvelope) -> Result<RacResponse, RacGatewayError>;
}

pub struct RacGateway<V, S, H>
where
    V: RacValidator,
    S: RacSigner,
    H: RacGatewayHandler,
{
    pub validator: V,
    pub signer: S,
    pub handler: H,
}

impl<V, S, H> RacGateway<V, S, H>
where
    V: RacValidator,
    S: RacSigner,
    H: RacGatewayHandler,
{
    pub fn new(validator: V, signer: S, handler: H) -> Self {
        Self {
            validator,
            signer,
            handler,
        }
    }

    pub fn dispatch(&self, env: &RacEnvelope) -> Result<RacResponse, RacGatewayError> {
        self.validator
            .validate(env)
            .map_err(|_| RacGatewayError::ValidationRejected)?;
        if !self.signer.verify(env) {
            return Err(RacGatewayError::SignatureRejected);
        }
        self.handler.handle(env).map_err(|_| RacGatewayError::HandlerFailed)
    }

    pub fn reject() -> RacResponse {
        RacResponse {
            code: RacResultCode::Rejected,
            alr_blob: alloc::vec::Vec::new(),
        }
    }
}
