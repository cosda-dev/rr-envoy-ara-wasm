//! Authority scope verification.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ScopeMask(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DelegationId(pub u64);

pub trait AuthorityVerifier {
    fn verify_scope(&self, scope: ScopeMask, delegation: DelegationId) -> bool;
}
