use alloc::vec::Vec;

use rr_infra_msis_core::MsisInstruction;
use rr_ze_lite::Hash32;

pub const MSIS_EXEC_IR_VERSION: u8 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncodedProgram {
    pub bytes: Vec<u8>,
    pub checksum: Hash32,
    pub instruction_count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedProgram {
    pub version: u8,
    pub instructions: Vec<MsisInstruction>,
    pub checksum: Hash32,
}
