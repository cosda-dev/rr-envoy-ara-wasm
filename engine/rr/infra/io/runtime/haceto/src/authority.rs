//! Authority-bound registration.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CapabilityToken(pub [u8; 32]);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegistrationId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AuthorityScope(pub u64);

pub trait AuthorityRegistrar {
    fn register(&mut self, scope: AuthorityScope, token: CapabilityToken) -> RegistrationId;
    fn revoke(&mut self, reg: RegistrationId);
    fn check(&self, scope: AuthorityScope, token: CapabilityToken) -> bool;
}
