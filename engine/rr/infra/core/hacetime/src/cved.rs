//! CVED binding checks.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CvedRef(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EvidenceHash(pub [u8; 32]);

pub trait CvedVerifier {
    fn verify_cved(&self, cved: CvedRef, evidence: EvidenceHash) -> bool;
}
