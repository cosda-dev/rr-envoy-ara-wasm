use alloc::vec::Vec;

pub trait PlbSync {
    type Batch;
    type Block;
    type Error;

    fn submit_batch(&self, batch: Self::Batch) -> Result<Self::Block, Self::Error>;
    fn fetch_blocks(&self, from: u64) -> Result<Vec<Self::Block>, Self::Error>;
}
