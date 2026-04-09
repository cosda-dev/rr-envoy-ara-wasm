/// Hash provider abstraction to avoid hard dependency in rr core.
pub trait HashProvider {
    fn hash(&self, data: &[u8]) -> Vec<u8>;
}

/// IPO stub: deterministic, non-cryptographic placeholder.
pub struct Fnv1aHasher;

impl HashProvider for Fnv1aHasher {
    fn hash(&self, data: &[u8]) -> Vec<u8> {
        let mut hash: u64 = 0xcbf29ce484222325;
        for b in data {
            hash ^= *b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash.to_le_bytes().to_vec()
    }
}

pub fn build_merkle<H: HashProvider>(leaves: Vec<Vec<u8>>, hasher: &H) -> Vec<Vec<u8>> {
    if leaves.is_empty() {
        return vec![];
    }

    let mut level = leaves;

    while level.len() > 1 {
        let mut next = Vec::new();

        for i in (0..level.len()).step_by(2) {
            let left = &level[i];
            let right = if i + 1 < level.len() { &level[i + 1] } else { left };

            let mut combined = Vec::with_capacity(left.len() + right.len());
            combined.extend(left);
            combined.extend(right);

            next.push(hasher.hash(&combined));
        }

        level = next;
    }

    level
}
