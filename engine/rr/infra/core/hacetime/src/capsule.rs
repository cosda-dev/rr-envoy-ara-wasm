//! WASM capsule descriptor for hacetime execution.

use crate::pre_execution::ModuleHash;
use crate::seal::SealSig;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CapsuleId(pub [u8; 32]);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CapsuleVersion(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WasmCapsule<'a> {
    pub id: CapsuleId,
    pub version: CapsuleVersion,
    pub module: ModuleHash,
    pub bytes: &'a [u8],
    pub seal: Option<SealSig>,
}
