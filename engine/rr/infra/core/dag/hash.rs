use sha2::{Digest, Sha256};

pub fn hash_bytes(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher.finalize().into()
}

pub fn hash_node_material(kind: u8, payload_hash: &[u8; 32], parents: &[[u8; 32]]) -> [u8; 32] {
    let mut ordered_parents = parents.to_vec();
    ordered_parents.sort();

    let mut hasher = Sha256::new();
    hasher.update([kind]);
    hasher.update(payload_hash);
    for p in ordered_parents {
        hasher.update(p);
    }
    hasher.finalize().into()
}

pub fn hash_pair(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(left);
    hasher.update(right);
    hasher.finalize().into()
}

