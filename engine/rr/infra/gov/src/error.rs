use core::fmt;

#[derive(Debug)]
pub enum GovernanceError {
    InvalidInput,
    CoordinationFailed,
    AllocationFailed,
    PolicyViolation,
    Internal,
}

impl fmt::Display for GovernanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GovernanceError::InvalidInput => write!(f, "invalid input"),
            GovernanceError::CoordinationFailed => write!(f, "coordination failed"),
            GovernanceError::AllocationFailed => write!(f, "allocation failed"),
            GovernanceError::PolicyViolation => write!(f, "policy violation"),
            GovernanceError::Internal => write!(f, "internal error"),
        }
    }
}

impl std::error::Error for GovernanceError {}
