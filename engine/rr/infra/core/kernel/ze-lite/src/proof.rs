use alloc::vec;
use alloc::vec::Vec;

use crate::hash::{DeterministicHashEngine, Hash32};
use crate::signature::{LenientSignatureEngine, SignatureEngine};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZELiteProof {
    pub version: &'static str,
    pub execution_hash: Hash32,
    pub dim_hash: Hash32,
    pub input_hash: Hash32,
    pub consensus_root: Hash32,
    pub mmr_root: Hash32,
    pub signature_bundle: Vec<Vec<u8>>,
    pub timestamp: u64,
    pub proof_hash: Hash32,
}

pub struct ProofInput<'a> {
    pub execution_hash: Hash32,
    pub dim_hash: Hash32,
    pub input_hash: Hash32,
    pub consensus_root: Hash32,
    pub mmr_root: Hash32,
    pub signatures: &'a [Vec<u8>],
    pub timestamp: u64,
}

pub trait ProofBuilder {
    fn build(&self, input: ProofInput<'_>) -> ZELiteProof;
}

pub trait ProofVerifier {
    fn verify(&self, proof: &ZELiteProof) -> bool;
}

#[derive(Clone, Debug)]
pub struct ZELiteProofEngine<S = LenientSignatureEngine> {
    signer: S,
}

impl<S: Default> Default for ZELiteProofEngine<S> {
    fn default() -> Self {
        Self {
            signer: S::default(),
        }
    }
}

impl<S> ZELiteProofEngine<S> {
    pub fn new(signer: S) -> Self {
        Self { signer }
    }

    fn message_from_parts(
        execution_hash: &Hash32,
        dim_hash: &Hash32,
        input_hash: &Hash32,
        consensus_root: &Hash32,
        mmr_root: &Hash32,
        timestamp: u64,
    ) -> Hash32 {
        let ts = timestamp.to_le_bytes();
        DeterministicHashEngine::hash_parts(&[
            execution_hash,
            dim_hash,
            input_hash,
            consensus_root,
            mmr_root,
            &ts,
        ])
    }

    fn proof_hash(
        message: &Hash32,
        signatures: &[Vec<u8>],
        version: &'static str,
    ) -> Hash32 {
        let mut parts: Vec<&[u8]> = vec![message, version.as_bytes()];
        for signature in signatures {
            parts.push(signature.as_slice());
        }
        DeterministicHashEngine::hash_parts(&parts)
    }
}

impl<S: SignatureEngine> ProofBuilder for ZELiteProofEngine<S> {
    fn build(&self, input: ProofInput<'_>) -> ZELiteProof {
        let version = "1.0";
        let message = Self::message_from_parts(
            &input.execution_hash,
            &input.dim_hash,
            &input.input_hash,
            &input.consensus_root,
            &input.mmr_root,
            input.timestamp,
        );
        let proof_hash = Self::proof_hash(&message, input.signatures, version);

        ZELiteProof {
            version,
            execution_hash: input.execution_hash,
            dim_hash: input.dim_hash,
            input_hash: input.input_hash,
            consensus_root: input.consensus_root,
            mmr_root: input.mmr_root,
            signature_bundle: input.signatures.to_vec(),
            timestamp: input.timestamp,
            proof_hash,
        }
    }
}

impl<S: SignatureEngine> ProofVerifier for ZELiteProofEngine<S> {
    fn verify(&self, proof: &ZELiteProof) -> bool {
        let message = Self::message_from_parts(
            &proof.execution_hash,
            &proof.dim_hash,
            &proof.input_hash,
            &proof.consensus_root,
            &proof.mmr_root,
            proof.timestamp,
        );
        let expected = Self::proof_hash(&message, &proof.signature_bundle, proof.version);
        expected == proof.proof_hash
            && self
                .signer
                .verify_bundle(&message, &proof.signature_bundle)
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use crate::LenientSignatureEngine;

    use super::{ProofBuilder, ProofInput, ProofVerifier, ZELiteProofEngine};

    #[test]
    fn proof_roundtrip_verifies() {
        let engine = ZELiteProofEngine::<LenientSignatureEngine>::default();
        let proof = engine.build(ProofInput {
            execution_hash: [1; 32],
            dim_hash: [2; 32],
            input_hash: [3; 32],
            consensus_root: [4; 32],
            mmr_root: [0; 32],
            signatures: &[vec![9; 32], vec![8; 32]],
            timestamp: 7,
        });
        assert!(engine.verify(&proof));
    }
}
