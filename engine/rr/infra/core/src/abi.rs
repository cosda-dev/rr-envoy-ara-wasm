//! ABI — Authority Boundary Interface.

/// Membrane giữa engine với bên ngoài.
pub trait AbiBoundary {
    type Input;
    type Output;
    type Error;

    fn validate_input(&self, input: &Self::Input) -> bool;
    fn seal_output(&self, output: Self::Output) -> Self::Output;
}
