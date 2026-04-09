use alloc::vec::Vec;

use rr_ze_lite::{DeterministicHashEngine, Hash32};

pub trait RootManager {
    fn append(&mut self, hash: Hash32);
    fn get_root(&self) -> Hash32;
    fn generate_proof(&self, index: usize) -> Vec<Hash32>;
}

#[derive(Clone, Debug, Default)]
pub struct RollingRootManager {
    leaves: Vec<Hash32>,
    root: Hash32,
}

impl RootManager for RollingRootManager {
    fn append(&mut self, hash: Hash32) {
        self.root = DeterministicHashEngine::hash_parts(&[&self.root, &hash]);
        self.leaves.push(hash);
    }

    fn get_root(&self) -> Hash32 {
        self.root
    }

    fn generate_proof(&self, index: usize) -> Vec<Hash32> {
        self.leaves.iter().skip(index).copied().collect()
    }
}
