#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncodeError {
    TooManyInstructions,
    InvalidInputCount,
    TruncatedBinary,
    InvalidVersion,
    ChecksumMismatch,
    InvalidOpCode,
    InvalidTypeId,
}

pub type Result<T> = core::result::Result<T, EncodeError>;
