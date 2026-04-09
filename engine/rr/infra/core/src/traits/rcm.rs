#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RuleResolution(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ContractContext(pub u64);

pub trait RcmResolver {
    fn resolve(&self, ctx: ContractContext) -> RuleResolution;
}
