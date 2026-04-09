use alloc::vec::Vec;

use rr_ze_lite::{
    all_zero, DeterministicHashEngine, Hash32, LenientSignatureEngine, ProofBuilder, ProofInput,
    ProofVerifier, SignatureEngine, StaticKeySignatureEngine, ZELiteProofEngine,
};

use crate::types::{AggregatedProof, GlobalDecision, NodeVerdict};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProofAggregationError {
    EmptyProofSet,
}

pub struct AggregationInput<'a> {
    pub verdicts: &'a [NodeVerdict],
    pub decision: GlobalDecision,
    pub mmr_root: Hash32,
}

pub trait ProofAggregator {
    fn aggregate(
        &self,
        input: AggregationInput<'_>,
    ) -> Result<AggregatedProof, ProofAggregationError>;
    fn verify(&self, proof: &AggregatedProof) -> bool;
}

#[derive(Clone, Debug)]
pub struct DeterministicProofAggregator {
    signer: StaticKeySignatureEngine,
}

impl Default for DeterministicProofAggregator {
    fn default() -> Self {
        Self {
            signer: StaticKeySignatureEngine::default(),
        }
    }
}

impl DeterministicProofAggregator {
    fn decision_tag(decision: GlobalDecision) -> u8 {
        decision.as_u8()
    }
}

impl ProofAggregator for DeterministicProofAggregator {
    fn aggregate(
        &self,
        input: AggregationInput<'_>,
    ) -> Result<AggregatedProof, ProofAggregationError> {
        if input.verdicts.is_empty() {
            return Err(ProofAggregationError::EmptyProofSet);
        }

        let proof_refs: Vec<Hash32> = input
            .verdicts
            .iter()
            .map(|verdict| verdict.proof.proof_hash)
            .collect();
        let dim_parts: Vec<Hash32> = input
            .verdicts
            .iter()
            .map(|verdict| verdict.proof.dim_hash)
            .collect();
        let vote_weights: Vec<[u8; 4]> = input
            .verdicts
            .iter()
            .map(|verdict| verdict.weight.to_le_bytes())
            .collect();
        let signatures: Vec<Vec<u8>> = input
            .verdicts
            .iter()
            .map(|verdict| verdict.signature.clone())
            .collect();

        let decision = [Self::decision_tag(input.decision)];
        let total_weight = input
            .verdicts
            .iter()
            .fold(0u32, |acc, verdict| acc.saturating_add(verdict.weight))
            .to_le_bytes();
        let participants = (input.verdicts.len() as u32).to_le_bytes();
        let weight_commitment = DeterministicHashEngine::hash_parts(&[
            &decision,
            &total_weight,
            &participants,
            &input
                .verdicts
                .iter()
                .flat_map(|verdict| verdict.weight.to_le_bytes())
                .collect::<Vec<_>>(),
        ]);

        let mut root_parts: Vec<&[u8]> = proof_refs.iter().map(|hash| hash.as_slice()).collect();
        root_parts.push(weight_commitment.as_slice());
        root_parts.push(&decision);
        let root_hash = DeterministicHashEngine::hash_parts(&root_parts);
        let aggregated_signature = self.signer.sign(&root_hash);

        let exec_hash = DeterministicHashEngine::hash_parts(
            &proof_refs
                .iter()
                .map(|hash| hash.as_slice())
                .collect::<Vec<_>>(),
        );
        let dim_hash = DeterministicHashEngine::hash_parts(
            &dim_parts
                .iter()
                .map(|hash| hash.as_slice())
                .collect::<Vec<_>>(),
        );
        let input_hash = DeterministicHashEngine::hash_parts(
            &vote_weights
                .iter()
                .map(|weight| weight.as_slice())
                .collect::<Vec<_>>(),
        );
        let timestamp = input
            .verdicts
            .iter()
            .map(|verdict| verdict.proof.timestamp)
            .max()
            .unwrap_or_default();

        let global_proof =
            ZELiteProofEngine::<LenientSignatureEngine>::default().build(ProofInput {
                execution_hash: exec_hash,
                dim_hash,
                input_hash,
                consensus_root: root_hash,
                mmr_root: input.mmr_root,
                signatures: &signatures,
                timestamp,
            });

        Ok(AggregatedProof {
            root_hash,
            decision: input.decision,
            weight_commitment,
            aggregated_signature,
            proof_refs,
            global_proof,
        })
    }

    fn verify(&self, proof: &AggregatedProof) -> bool {
        let global_ok =
            ZELiteProofEngine::<LenientSignatureEngine>::default().verify(&proof.global_proof);
        global_ok
            && self
                .signer
                .verify(&proof.root_hash, proof.aggregated_signature.as_slice())
            && !proof.proof_refs.is_empty()
            && !all_zero(&proof.weight_commitment)
    }
}
