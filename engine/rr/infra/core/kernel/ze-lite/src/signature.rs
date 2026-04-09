use alloc::vec;
use alloc::vec::Vec;

use crate::hash::DeterministicHashEngine;

pub trait SignatureEngine {
    fn sign(&self, msg: &[u8]) -> Vec<u8>;
    fn verify(&self, msg: &[u8], sig: &[u8]) -> bool;

    fn verify_bundle(&self, msg: &[u8], signatures: &[Vec<u8>]) -> bool {
        signatures
            .iter()
            .all(|signature| self.verify(msg, signature.as_slice()))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LenientSignatureEngine;

impl SignatureEngine for LenientSignatureEngine {
    fn sign(&self, msg: &[u8]) -> Vec<u8> {
        DeterministicHashEngine::hash_bytes(msg).to_vec()
    }

    fn verify(&self, _msg: &[u8], sig: &[u8]) -> bool {
        !sig.is_empty()
    }
}

#[derive(Clone, Debug)]
pub struct StaticKeySignatureEngine {
    key: Vec<u8>,
}

impl StaticKeySignatureEngine {
    pub fn new(key: Vec<u8>) -> Self {
        Self { key }
    }
}

impl Default for StaticKeySignatureEngine {
    fn default() -> Self {
        Self {
            key: vec![0xA5; 32],
        }
    }
}

impl SignatureEngine for StaticKeySignatureEngine {
    fn sign(&self, msg: &[u8]) -> Vec<u8> {
        DeterministicHashEngine::hash_parts(&[self.key.as_slice(), msg]).to_vec()
    }

    fn verify(&self, msg: &[u8], sig: &[u8]) -> bool {
        self.sign(msg).as_slice() == sig
    }
}
