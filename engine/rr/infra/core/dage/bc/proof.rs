#[derive(Clone, Debug)]
pub struct MerkleProof {
    pub path: Vec<Vec<u8>>,
    pub index: usize,
}

pub fn generate_proof(_leaves: &[Vec<u8>], target_index: usize) -> MerkleProof {
    // IPO stub
    MerkleProof {
        path: Vec::new(),
        index: target_index,
    }
}
