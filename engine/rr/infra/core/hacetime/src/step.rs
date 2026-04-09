//! Step result and fault mapping for deterministic execution.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepFault {
    InvalidModule,
    Unauthorized,
    OutOfFuel,
    DeterminismViolation,
    Trap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepResult {
    Ready,
    Pending,
    Failed(StepFault),
}
