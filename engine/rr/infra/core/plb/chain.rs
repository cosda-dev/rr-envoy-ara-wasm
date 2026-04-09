use alloc::vec::Vec;

use crate::plb::block::PlbBlock;

#[derive(Default, Debug)]
pub struct PolyLedger {
    pub chain: Vec<PlbBlock>,
}

impl PolyLedger {
    pub fn append_block(&mut self, block: PlbBlock) {
        self.chain.push(block);
    }
}
