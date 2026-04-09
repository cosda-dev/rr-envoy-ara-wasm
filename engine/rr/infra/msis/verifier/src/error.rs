#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerifyError {
    ProgramInvalid,
    ConstraintBuildFailed,
    DecodeFailed,
}

pub type Result<T> = core::result::Result<T, VerifyError>;
