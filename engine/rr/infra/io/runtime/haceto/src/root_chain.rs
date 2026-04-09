//! Root chain + ledger anchor stubs (sovereignty layer).

use heapless::Vec;

use crate::trace::{hash_bytes, Hash};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RootBlock {
    pub index: u64,
    pub prev_root_hash: Hash,
    pub merkle_root: Hash,
    pub event_count: u64,
    pub ts: u64,
    pub rc_hash: Hash,
    pub dim_hash: Hash,
    pub block_hash: Hash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnchorCommit {
    pub root_chain_head: Hash,
    pub range_start: u64,
    pub range_end: u64,
    pub aggregated_root: Hash,
    pub ze_commitment: Hash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LedgerAnchor {
    pub tx_hash: Hash,
    pub committed_root: Hash,
    pub timestamp: u64,
}

pub struct RootChain<const N: usize> {
    pub blocks: Vec<RootBlock, N>,
}

impl<const N: usize> RootChain<N> {
    pub const fn new() -> Self {
        Self { blocks: Vec::new() }
    }

    pub fn push(&mut self, block: RootBlock) -> Result<(), ()> {
        self.blocks.push(block).map_err(|_| ())
    }

    pub fn head_hash(&self) -> Hash {
        self.blocks
            .last()
            .map(|b| b.block_hash)
            .unwrap_or([0u8; 32])
    }

    pub fn last_index(&self) -> u64 {
        self.blocks.last().map(|b| b.index).unwrap_or(0)
    }
}

pub fn hash_block(block: &RootBlock) -> Hash {
    let mut buf = [0u8; 152];
    buf[..8].copy_from_slice(&block.index.to_le_bytes());
    buf[8..40].copy_from_slice(&block.prev_root_hash);
    buf[40..72].copy_from_slice(&block.merkle_root);
    buf[72..80].copy_from_slice(&block.event_count.to_le_bytes());
    buf[80..88].copy_from_slice(&block.ts.to_le_bytes());
    buf[88..120].copy_from_slice(&block.rc_hash);
    buf[120..152].copy_from_slice(&block.dim_hash);
    hash_bytes(&buf)
}

pub fn build_anchor_commit(
    head: Hash,
    range_start: u64,
    range_end: u64,
    aggregated_root: Hash,
    ze_commitment: Hash,
) -> AnchorCommit {
    AnchorCommit {
        root_chain_head: head,
        range_start,
        range_end,
        aggregated_root,
        ze_commitment,
    }
}
