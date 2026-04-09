use crate::types::Alr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZeProof {
    pub scheme: &'static str,
    pub digest: [u8; 32],
}

pub trait ProofEngine {
    fn generate(&self, alr: &Alr) -> ZeProof;
}

