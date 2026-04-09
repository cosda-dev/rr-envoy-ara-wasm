//! Framework-agnostic HTTP bridge helpers for HASI.
//! This keeps transport adapters thin while routing/dispatch stays in HasiRouter.

#[cfg(feature = "salvo-bridge")]
use std::string::String;
#[cfg(feature = "salvo-bridge")]
use std::vec::Vec;
#[cfg(feature = "salvo-bridge")]
use std::{error::Error, fmt};

#[cfg(feature = "salvo-bridge")]
use crate::{hasi_filter_realm, hasi_read_artifact};

#[cfg(feature = "salvo-bridge")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HasiHttpError {
    InvalidPath,
    ReadFailed,
}

#[cfg(feature = "salvo-bridge")]
impl fmt::Display for HasiHttpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            HasiHttpError::InvalidPath => "invalid HURI path",
            HasiHttpError::ReadFailed => "artifact read failed",
        };
        write!(f, "{msg}")
    }
}

#[cfg(feature = "salvo-bridge")]
impl Error for HasiHttpError {}

/// Normalize a URL path to canonical HURI string.
///
/// Examples:
/// - `/ha/rosa/test` -> `ha:/rosa/test`
/// - `ha:/rosa/test` -> `ha:/rosa/test`
#[cfg(feature = "salvo-bridge")]
pub fn normalize_huri(path: &str) -> Result<String, HasiHttpError> {
    if path.is_empty() {
        return Err(HasiHttpError::InvalidPath);
    }

    if path.starts_with("ha:/") {
        return Ok(path.to_string());
    }

    if let Some(rest) = path.strip_prefix('/') {
        if rest.is_empty() {
            return Err(HasiHttpError::InvalidPath);
        }
        return Ok(format!("ha:/{rest}"));
    }

    Ok(format!("ha:/{path}"))
}

/// Read artifact bytes for a HURI and apply realm filter.
#[cfg(feature = "salvo-bridge")]
pub fn read_filtered_artifact(huri: &str, realm: &str) -> Result<Vec<u8>, HasiHttpError> {
    let bytes = hasi_read_artifact(huri).map_err(|_| HasiHttpError::ReadFailed)?;
    Ok(hasi_filter_realm(bytes, realm))
}
