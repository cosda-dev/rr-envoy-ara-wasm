use rr_ze_lite::{Hash32, LenientSignatureEngine, ProofVerifier, ZELiteProof, ZELiteProofEngine};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitStatus {
    Approve,
    Reject,
    Defer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerificationLevel {
    Proof,
    Replay,
    Both,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitVerdict {
    pub id: String,
    pub status: CommitStatus,
    pub weight: u32,
    pub reason: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayReceipt {
    pub matched: bool,
    pub computed_hash: Hash32,
    pub expected_hash: Hash32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlrRecord {
    pub id: String,
    pub verdict: CommitStatus,
    pub execution_hash: Hash32,
    pub dim_hash: Hash32,
    pub proof_hash: Hash32,
    pub root_hash: Hash32,
    pub verification_level: VerificationLevel,
    pub weight: u32,
    pub reason: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitError {
    InvalidProof,
    ReplayMismatch,
    MissingVerification,
    StateApplyFailed,
}

pub trait AREVerifier {
    fn verify(&self, proof: &ZELiteProof) -> bool;

    fn verify_with_replay(
        &self,
        proof: &ZELiteProof,
        replay: Option<&ReplayReceipt>,
    ) -> Result<VerificationLevel, CommitError>;
}

pub trait ALRBuilder {
    fn build(
        &self,
        verdict: &CommitVerdict,
        proof: &ZELiteProof,
        level: VerificationLevel,
        root_hash: Hash32,
    ) -> AlrRecord;
}

pub trait LedgerWriter {
    fn append(&mut self, alr: &AlrRecord) -> Hash32;
}

pub trait StateApplier {
    fn apply(&mut self, alr: &AlrRecord) -> Result<(), ()>;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DeterministicAreVerifier;

impl AREVerifier for DeterministicAreVerifier {
    fn verify(&self, proof: &ZELiteProof) -> bool {
        ZELiteProofEngine::<LenientSignatureEngine>::default().verify(proof)
    }

    fn verify_with_replay(
        &self,
        proof: &ZELiteProof,
        replay: Option<&ReplayReceipt>,
    ) -> Result<VerificationLevel, CommitError> {
        let proof_ok = self.verify(proof);

        match (proof_ok, replay) {
            (true, None) => Ok(VerificationLevel::Proof),
            (true, Some(receipt))
                if receipt.matched && receipt.expected_hash == proof.execution_hash =>
            {
                Ok(VerificationLevel::Both)
            }
            (true, Some(_)) => Ok(VerificationLevel::Proof),
            (false, Some(receipt))
                if receipt.matched
                    && receipt.computed_hash == proof.execution_hash
                    && receipt.expected_hash == proof.execution_hash =>
            {
                Ok(VerificationLevel::Replay)
            }
            (false, Some(_)) => Err(CommitError::ReplayMismatch),
            (false, None) => Err(CommitError::MissingVerification),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DeterministicAlrRecordBuilder;

impl ALRBuilder for DeterministicAlrRecordBuilder {
    fn build(
        &self,
        verdict: &CommitVerdict,
        proof: &ZELiteProof,
        level: VerificationLevel,
        root_hash: Hash32,
    ) -> AlrRecord {
        AlrRecord {
            id: verdict.id.clone(),
            verdict: verdict.status,
            execution_hash: proof.execution_hash,
            dim_hash: proof.dim_hash,
            proof_hash: proof.proof_hash,
            root_hash,
            verification_level: level,
            weight: verdict.weight,
            reason: verdict.reason.clone(),
            timestamp: verdict.timestamp,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct NoopStateApplier;

impl StateApplier for NoopStateApplier {
    fn apply(&mut self, _alr: &AlrRecord) -> Result<(), ()> {
        Ok(())
    }
}

pub fn are_pipeline<V, B, L, S>(
    verifier: &V,
    builder: &B,
    ledger: &mut L,
    mut applier: Option<&mut S>,
    verdict: &CommitVerdict,
    proof: &ZELiteProof,
    replay: Option<&ReplayReceipt>,
) -> Result<AlrRecord, CommitError>
where
    V: AREVerifier,
    B: ALRBuilder,
    L: LedgerWriter,
    S: StateApplier,
{
    let level = verifier.verify_with_replay(proof, replay)?;
    let mut alr = builder.build(verdict, proof, level, [0u8; 32]);
    let root_hash = ledger.append(&alr);
    alr.root_hash = root_hash;

    if matches!(alr.verdict, CommitStatus::Approve) {
        if let Some(applier) = applier.as_mut() {
            applier
                .apply(&alr)
                .map_err(|_| CommitError::StateApplyFailed)?;
        }
    }

    Ok(alr)
}

#[cfg(test)]
mod tests {
    use rr_ze_lite::{DeterministicHashEngine, ProofBuilder, ProofInput, ZELiteProofEngine};

    use super::{
        are_pipeline, CommitStatus, CommitVerdict, DeterministicAlrRecordBuilder,
        DeterministicAreVerifier, LedgerWriter, NoopStateApplier, ReplayReceipt,
    };

    #[derive(Default)]
    struct TestLedger {
        root: [u8; 32],
    }

    impl LedgerWriter for TestLedger {
        fn append(&mut self, alr: &super::AlrRecord) -> [u8; 32] {
            self.root = DeterministicHashEngine::hash_parts(&[
                alr.id.as_bytes(),
                &alr.execution_hash,
                &alr.proof_hash,
            ]);
            self.root
        }
    }

    fn build_proof() -> rr_ze_lite::ZELiteProof {
        ZELiteProofEngine::<rr_ze_lite::LenientSignatureEngine>::default().build(ProofInput {
            execution_hash: [1; 32],
            dim_hash: [2; 32],
            input_hash: [3; 32],
            consensus_root: [4; 32],
            mmr_root: [0; 32],
            signatures: &[vec![8; 32]],
            timestamp: 10,
        })
    }

    #[test]
    fn commit_pipeline_accepts_valid_proof() {
        let proof = build_proof();
        let verdict = CommitVerdict {
            id: String::from("alr:1"),
            status: CommitStatus::Approve,
            weight: 70,
            reason: String::from("approved"),
            timestamp: proof.timestamp,
        };
        let mut ledger = TestLedger::default();
        let mut applier = NoopStateApplier;

        let alr = are_pipeline(
            &DeterministicAreVerifier,
            &DeterministicAlrRecordBuilder,
            &mut ledger,
            Some(&mut applier),
            &verdict,
            &proof,
            None,
        )
        .expect("commit");

        assert_eq!(alr.verdict, CommitStatus::Approve);
        assert_ne!(alr.root_hash, [0u8; 32]);
    }

    #[test]
    fn commit_pipeline_accepts_replay_fallback() {
        let mut proof = build_proof();
        proof.proof_hash[0] ^= 0x11;

        let verdict = CommitVerdict {
            id: String::from("alr:2"),
            status: CommitStatus::Approve,
            weight: 70,
            reason: String::from("replay"),
            timestamp: proof.timestamp,
        };
        let replay = ReplayReceipt {
            matched: true,
            computed_hash: proof.execution_hash,
            expected_hash: proof.execution_hash,
        };

        let alr = are_pipeline(
            &DeterministicAreVerifier,
            &DeterministicAlrRecordBuilder,
            &mut TestLedger::default(),
            None::<&mut NoopStateApplier>,
            &verdict,
            &proof,
            Some(&replay),
        )
        .expect("replay commit");

        assert_eq!(alr.verification_level, super::VerificationLevel::Replay);
    }
}
