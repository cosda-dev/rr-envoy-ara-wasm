#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AuthorityVerdict(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Action(pub u64);

pub trait ArmManager {
    fn authorize(&self, action: Action) -> AuthorityVerdict;
}
