use crate::hash::hash_pair;
use crate::types::{Dag, NodeId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InclusionProof {
    pub target: [u8; 32],
    pub path: Vec<([u8; 32], bool)>,
    pub root: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MerkleDag {
    pub leaves: Vec<[u8; 32]>,
    pub root: [u8; 32],
}

impl MerkleDag {
    pub fn from_dag(dag: &Dag) -> Self {
        let mut leaves: Vec<[u8; 32]> = dag.nodes.iter().map(|n| n.hash).collect();
        leaves.sort();
        let root = root_from_leaves(&leaves);
        Self { leaves, root }
    }

    pub fn build_proof(&self, target: NodeId) -> Option<InclusionProof> {
        let mut level = self.leaves.clone();
        let mut idx = level.iter().position(|h| *h == target)?;
        let mut path = Vec::new();

        while level.len() > 1 {
            if level.len() % 2 == 1 {
                let last = *level.last().unwrap_or(&[0u8; 32]);
                level.push(last);
            }

            let sibling_idx = if idx % 2 == 0 { idx + 1 } else { idx - 1 };
            let sibling_on_left = idx % 2 == 1;
            path.push((level[sibling_idx], sibling_on_left));

            let mut next = Vec::with_capacity(level.len() / 2);
            for pair in level.chunks_exact(2) {
                let p = hash_pair(&pair[0], &pair[1]);
                next.push(p);
            }
            idx /= 2;
            level = next;
        }

        Some(InclusionProof {
            target,
            path,
            root: self.root,
        })
    }
}

pub fn verify_proof(p: &InclusionProof) -> bool {
    let mut cur = p.target;
    for (sibling, sibling_on_left) in &p.path {
        cur = if *sibling_on_left {
            hash_pair(sibling, &cur)
        } else {
            hash_pair(&cur, sibling)
        };
    }
    cur == p.root
}

fn root_from_leaves(leaves: &[[u8; 32]]) -> [u8; 32] {
    if leaves.is_empty() {
        return [0u8; 32];
    }
    let mut level = leaves.to_vec();
    while level.len() > 1 {
        if level.len() % 2 == 1 {
            let last = *level.last().unwrap_or(&[0u8; 32]);
            level.push(last);
        }
        let mut next = Vec::with_capacity(level.len() / 2);
        for pair in level.chunks_exact(2) {
            next.push(hash_pair(&pair[0], &pair[1]));
        }
        level = next;
    }
    level[0]
}

#[cfg(test)]
mod tests {
    use super::{verify_proof, MerkleDag};
    use crate::builder::build_from_hasi;

    #[test]
    fn inclusion_roundtrip() {
        let dag = build_from_hasi(b"in", b"out", &[b"a".to_vec(), b"b".to_vec()]);
        let md = MerkleDag::from_dag(&dag);
        let target = md.leaves[1];
        let proof = md.build_proof(target).expect("proof");
        assert!(verify_proof(&proof));
    }
}
