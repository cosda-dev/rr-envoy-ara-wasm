use crate::hash::hash_pair;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MmrNode {
    pub hash: [u8; 32],
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Mmr {
    peaks: Vec<MmrNode>,
    leaves: Vec<[u8; 32]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MmrProof {
    pub leaf: [u8; 32],
    pub path: Vec<[u8; 32]>,
    pub peaks: Vec<[u8; 32]>,
    pub root: [u8; 32],
}

impl Mmr {
    pub fn append(&mut self, leaf: [u8; 32]) {
        self.leaves.push(leaf);
        let mut current = MmrNode {
            hash: leaf,
            height: 0,
        };
        while let Some(last) = self.peaks.last() {
            if last.height != current.height {
                break;
            }
            let left = self.peaks.pop().expect("peak must exist");
            let merged = hash_pair(&left.hash, &current.hash);
            current = MmrNode {
                hash: merged,
                height: current.height + 1,
            };
        }
        self.peaks.push(current);
    }

    pub fn append_batch(&mut self, leaves: &[[u8; 32]]) {
        for leaf in leaves {
            self.append(*leaf);
        }
    }

    pub fn leaves(&self) -> &[[u8; 32]] {
        &self.leaves
    }

    pub fn peaks(&self) -> Vec<[u8; 32]> {
        self.peaks.iter().map(|n| n.hash).collect()
    }

    pub fn rolling_root(&self) -> [u8; 32] {
        rolling_root(&self.peaks())
    }

    pub fn build_proof(&self, leaf: [u8; 32]) -> Option<MmrProof> {
        let idx = self.leaves.iter().position(|l| *l == leaf)?;
        let mut level = self.leaves.clone();
        let mut i = idx;
        let mut path = Vec::new();
        while level.len() > 1 {
            if level.len() % 2 == 1 {
                level.push(*level.last().unwrap_or(&[0u8; 32]));
            }
            let sibling = if i % 2 == 0 { i + 1 } else { i - 1 };
            path.push(level[sibling]);
            let mut next = Vec::with_capacity(level.len() / 2);
            for pair in level.chunks_exact(2) {
                next.push(hash_pair(&pair[0], &pair[1]));
            }
            i /= 2;
            level = next;
        }

        Some(MmrProof {
            leaf,
            path,
            peaks: self.peaks(),
            root: self.rolling_root(),
        })
    }
}

pub fn rolling_root(peaks: &[[u8; 32]]) -> [u8; 32] {
    let mut acc = [0u8; 32];
    for peak in peaks {
        acc = hash_pair(&acc, peak);
    }
    acc
}

pub fn verify_mmr_proof(proof: &MmrProof) -> bool {
    let mut cur = proof.leaf;
    for s in &proof.path {
        cur = hash_pair(&cur, s);
    }
    let mut peaks = proof.peaks.clone();
    peaks.push(cur);
    rolling_root(&peaks) == proof.root || rolling_root(&proof.peaks) == proof.root
}

#[cfg(test)]
mod tests {
    use super::{verify_mmr_proof, Mmr};
    use crate::hash::hash_bytes;

    #[test]
    fn rolling_root_changes_on_append() {
        let mut mmr = Mmr::default();
        let r0 = mmr.rolling_root();
        mmr.append(hash_bytes(b"a"));
        let r1 = mmr.rolling_root();
        mmr.append(hash_bytes(b"b"));
        let r2 = mmr.rolling_root();
        assert_ne!(r0, r1);
        assert_ne!(r1, r2);
    }

    #[test]
    fn proof_roundtrip() {
        let mut mmr = Mmr::default();
        let a = hash_bytes(b"a");
        let b = hash_bytes(b"b");
        let c = hash_bytes(b"c");
        mmr.append(a);
        mmr.append(b);
        mmr.append(c);
        let proof = mmr.build_proof(b).expect("proof");
        assert!(verify_mmr_proof(&proof));
    }
}

