#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MemoryGuard;

pub trait MemoryBoundary {
    fn allow(&self) -> bool;
}
