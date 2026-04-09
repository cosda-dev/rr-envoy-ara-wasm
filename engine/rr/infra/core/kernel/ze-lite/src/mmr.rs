use crate::hash::{DeterministicHashEngine, Hash32};
use crate::proof::ZELiteProof;

pub trait MMRLinker {
    fn link(&self, prev_root: &Hash32, proof: &ZELiteProof) -> Hash32;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RollingMmrLinker;

impl MMRLinker for RollingMmrLinker {
    fn link(&self, prev_root: &Hash32, proof: &ZELiteProof) -> Hash32 {
        DeterministicHashEngine::hash_parts(&[prev_root, &proof.execution_hash, &proof.proof_hash])
    }
}
