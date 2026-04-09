use alloc::string::String;

use crate::plb::PlbBlock;

#[derive(Clone, Debug)]
pub struct ForkPoint {
    pub index: u64,
    pub base_hash: String,
}

pub struct ForkDetector;

impl ForkDetector {
    pub fn detect_fork(a: &[PlbBlock], b: &[PlbBlock]) -> Option<ForkPoint> {
        let len = a.len().min(b.len());

        for i in 0..len {
            if a[i].block_hash != b[i].block_hash {
                return Some(ForkPoint {
                    index: a[i].index,
                    base_hash: a[i].prev_hash.clone(),
                });
            }
        }

        None
    }
}
