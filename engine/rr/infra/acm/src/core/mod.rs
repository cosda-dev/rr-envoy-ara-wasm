//! Core ACM context + scope types.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NkcPhase {
    A,
    B,
    C,
    D,
    E,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeBranch {
    PA,
    PD,
    PL,
    CA,
    CD,
    CL,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcmContext {
    pub phase: NkcPhase,
    pub scope: ScopeBranch,
    pub authority_level: u8,
}

impl AcmContext {
    pub fn new(phase: NkcPhase, scope: ScopeBranch, authority_level: u8) -> Self {
        Self {
            phase,
            scope,
            authority_level,
        }
    }
}
