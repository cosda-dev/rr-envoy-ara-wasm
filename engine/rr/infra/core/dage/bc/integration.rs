use super::merkle::tree::{build_merkle, HashProvider};

pub fn snapshot_to_root<H: HashProvider>(hashes: Vec<Vec<u8>>, hasher: &H) -> Vec<u8> {
    build_merkle(hashes, hasher)
        .last()
        .cloned()
        .unwrap_or_default()
}
