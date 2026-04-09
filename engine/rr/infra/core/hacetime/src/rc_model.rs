//! RC model checks.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RcModelType {
    Linear,
    Cyclic,
    Parallel,
    Monadic,
}

pub trait RcModelValidator {
    fn validate(&self, model: RcModelType) -> bool;
}
