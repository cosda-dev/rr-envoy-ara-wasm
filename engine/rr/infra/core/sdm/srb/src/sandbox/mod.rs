//! Sandbox boundaries for projection-only execution.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SandboxRule {
    ProjectionOnly,
    NoKernelMutation,
}

pub trait SandboxEnforcer {
    fn check(&self, rule: SandboxRule) -> bool;
}
