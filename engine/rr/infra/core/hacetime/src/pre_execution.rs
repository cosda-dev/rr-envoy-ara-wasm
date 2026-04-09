//! Pre-execution validation hooks.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ModuleHash(pub [u8; 32]);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AuthorityId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CapabilityToken(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SealSignature(pub [u8; 64]);

pub trait PreExecutionValidator {
    fn verify_module(&self, module: ModuleHash) -> bool;
    fn verify_signature(&self, sig: SealSignature) -> bool;
}
