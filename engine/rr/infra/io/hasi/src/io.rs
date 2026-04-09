//! Simple HASI IO helpers for Salvo bridge.
//! Only compiled when the `salvo-bridge` feature is enabled (std).

use std::{fs, io, path::PathBuf};

/// Resolve a HURI like `ha:/foo/bar` into a local filesystem path under `ha/`.
fn huri_to_path(huri: &str) -> Option<PathBuf> {
    // strip `ha:/` or leading `/ha/`
    let trimmed = huri
        .strip_prefix("ha:/")
        .or_else(|| huri.strip_prefix("/ha/"))
        .or_else(|| huri.strip_prefix("ha://"))
        .unwrap_or(huri);

    if trimmed.is_empty() {
        return None;
    }

    let mut pb = PathBuf::from("ha");
    pb.extend(trimmed.split('/').filter(|s| !s.is_empty()));
    Some(pb)
}

/// Read artifact bytes from the resolved path.
pub fn read_artifact(huri: &str) -> Result<Vec<u8>, io::Error> {
    let path = huri_to_path(huri)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "empty HURI"))?;
    fs::read(path)
}

/// Apply realm-based filtering (placeholder pass-through).
pub fn filter_realm(bytes: Vec<u8>, _realm: &str) -> Vec<u8> {
    bytes
}
