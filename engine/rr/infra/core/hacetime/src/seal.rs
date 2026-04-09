//! Seal verification stubs.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SealSig(pub [u8; 64]);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MetaVersion(pub u32);

pub trait SealVerifier {
    fn verify(&self, sig: SealSig, version: MetaVersion) -> bool;
}
