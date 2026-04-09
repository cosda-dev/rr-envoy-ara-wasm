use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone, Debug)]
pub struct PlbBlock {
    pub index: u64,
    pub prev_hash: String,
    pub merkle_root: String,
    pub bca_records: Vec<String>,
    pub block_hash: String,
}
