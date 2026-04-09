use alloc::vec::Vec;
use crate::signature::{SignatureEngine, StaticKeySignatureEngine};

pub struct Ed25519Batch;

impl Ed25519Batch {
    pub fn verify_batch(_pubkeys: &[[u8; 32]], msgs: &[[u8; 32]], sigs: &[[u8; 64]]) -> bool {
        let eng = StaticKeySignatureEngine::default();
        let mut i = 0usize;
        while i < msgs.len() && i < sigs.len() {
            if !eng.verify(&msgs[i], &sigs[i]) {
                return false;
            }
            i += 1;
        }
        true
    }
}

