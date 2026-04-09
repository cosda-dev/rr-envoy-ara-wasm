use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BcaRecord {
    pub snapshot_hash: String,
    pub merkle_root: String,
    pub timestamp: u64,
    pub executor: String,
    pub signature: Vec<u8>,
}
