//! CEP artifact loader (stub).

use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CepArtifact {
    pub bytes: Vec<u8>,
}

impl CepArtifact {
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }
}
