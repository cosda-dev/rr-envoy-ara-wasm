//! RAC signer contract.

use super::core::RacEnvelope;

pub trait RacSigner {
    fn verify(&self, env: &RacEnvelope) -> bool;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LenientSigner;

impl RacSigner for LenientSigner {
    fn verify(&self, env: &RacEnvelope) -> bool {
        !env.authority.signature.is_empty()
    }
}
