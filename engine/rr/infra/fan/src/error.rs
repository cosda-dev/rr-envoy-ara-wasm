use core::fmt;
use alloc::string::String;

/// FAN Resolution Errors - Canonical error taxonomy
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FanError {
    /// FAN not found in registry
    NotFound,
    /// FAN is deprecated
    Deprecated,
    /// Version mismatch
    VersionMismatch,
    /// Invalid FAN format
    InvalidFormat,
    /// Registry access denied
    AccessDenied,
    /// Signature validation failed
    SignatureInvalid,
    /// Policy violation
    PolicyViolation,
    /// Invalid alias URI format.
    AliasInvalid,
    /// Alias URI not found in index.
    AliasNotFound,
    /// Alias URI conflicts with existing mapping.
    AliasConflict,
    /// Strict dependency is missing.
    DependencyMissing,
    /// Circular dependency detected in FAN graph.
    DependencyCycle,
    /// Version lock mismatch for deterministic resolution.
    VersionLockMismatch,
    /// Required execution route is unavailable.
    RouteUnavailable,
    /// Registry corruption
    RegistryCorrupted,
    /// Network error (for cloud sync)
    NetworkError,
    /// Timeout
    Timeout,
    /// Custom error with message
    Custom(String),
}

impl fmt::Display for FanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FanError::NotFound => write!(f, "FAN not found in registry"),
            FanError::Deprecated => write!(f, "FAN is deprecated"),
            FanError::VersionMismatch => write!(f, "Version mismatch"),
            FanError::InvalidFormat => write!(f, "Invalid FAN format"),
            FanError::AccessDenied => write!(f, "Registry access denied"),
            FanError::SignatureInvalid => write!(f, "Signature validation failed"),
            FanError::PolicyViolation => write!(f, "Policy violation"),
            FanError::AliasInvalid => write!(f, "Invalid alias URI"),
            FanError::AliasNotFound => write!(f, "Alias URI not found"),
            FanError::AliasConflict => write!(f, "Alias conflict detected"),
            FanError::DependencyMissing => write!(f, "Strict dependency missing"),
            FanError::DependencyCycle => write!(f, "Dependency cycle detected"),
            FanError::VersionLockMismatch => write!(f, "Version lock mismatch"),
            FanError::RouteUnavailable => write!(f, "Execution route unavailable"),
            FanError::RegistryCorrupted => write!(f, "Registry corruption detected"),
            FanError::NetworkError => write!(f, "Network error during registry sync"),
            FanError::Timeout => write!(f, "Operation timeout"),
            FanError::Custom(msg) => write!(f, "Custom error: {}", msg),
        }
    }
}

impl From<&str> for FanError {
    fn from(msg: &str) -> Self {
        FanError::Custom(String::from(msg))
    }
}

impl From<String> for FanError {
    fn from(msg: String) -> Self {
        FanError::Custom(msg)
    }
}

/// Result type for FAN operations
pub type FanResult<T> = Result<T, FanError>;

/// Error conversion utilities
pub trait FanErrorExt {
    fn into_fan_error(self) -> FanError;
}

impl FanErrorExt for &str {
    fn into_fan_error(self) -> FanError {
        FanError::Custom(String::from(self))
    }
}

impl FanErrorExt for String {
    fn into_fan_error(self) -> FanError {
        FanError::Custom(self)
    }
}

impl From<hace_fem_fan::ResolveError> for FanError {
    fn from(err: hace_fem_fan::ResolveError) -> Self {
        match err {
            hace_fem_fan::ResolveError::InvalidAlias => FanError::AliasInvalid,
            hace_fem_fan::ResolveError::AliasNotFound => FanError::AliasNotFound,
            hace_fem_fan::ResolveError::DuplicateAlias => FanError::AliasConflict,
            hace_fem_fan::ResolveError::UnknownFanType => FanError::InvalidFormat,
            _ => FanError::PolicyViolation,
        }
    }
}
