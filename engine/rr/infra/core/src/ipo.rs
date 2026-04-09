//! IPO — Input/Process/Output trait surface (no_std).
//!
//! Purpose: normalize an execution unit into a deterministic IPO interface
//! for pipeline composition.

/// Canonical IPO result type.
pub type IpoResult<T, E> = core::result::Result<T, E>;

/// Minimal execution context for IPO nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IpoContext {
    pub authority_level: u8,
}

/// IPO node trait — deterministic processing.
pub trait IpoNode {
    type Input;
    type Output;
    type Error;

    /// Process input into output. Must be deterministic.
    fn process(&self, input: Self::Input) -> IpoResult<Self::Output, Self::Error>;

    /// Optional context-aware processing (default delegates to `process`).
    fn process_with_ctx(
        &self,
        input: Self::Input,
        _ctx: IpoContext,
    ) -> IpoResult<Self::Output, Self::Error> {
        self.process(input)
    }
}
