//! Execution errors for CEP runtime.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecError {
    InvalidWasm,
    WasiForbidden,
    MissingEntrypoint,
    OutOfFuel,
    Trap,
    Host,
}
