use alloc::string::String;
use core::fmt::Write;

use crate::plb::PlbBlock;

#[derive(Debug)]
pub enum ChainError {
    InvalidPrevHash,
    InvalidIndex,
    InvalidHash,
}

pub struct ChainValidator;

impl ChainValidator {
    pub fn validate_chain(chain: &[PlbBlock]) -> Result<(), ChainError> {
        if chain.is_empty() {
            return Ok(());
        }

        for i in 1..chain.len() {
            let prev = &chain[i - 1];
            let curr = &chain[i];

            if curr.index != prev.index + 1 {
                return Err(ChainError::InvalidIndex);
            }

            if curr.prev_hash != prev.block_hash {
                return Err(ChainError::InvalidPrevHash);
            }

            let expected = Self::compute_hash(curr.index, &curr.prev_hash, &curr.merkle_root);
            if curr.block_hash != expected {
                return Err(ChainError::InvalidHash);
            }
        }

        Ok(())
    }

    fn compute_hash(index: u64, prev_hash: &str, merkle_root: &str) -> String {
        let mut out = String::new();
        let _ = write!(&mut out, "{}:{}:{}", index, prev_hash, merkle_root);
        out
    }
}
