//! File backend trait for Flatbase/SOD storage.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileError {
    NotFound,
    PermissionDenied,
    Io,
    InvalidPath,
    BufferTooSmall,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileMetadata {
    pub size_bytes: u64,
    pub readonly: bool,
}

/// Minimal file backend contract using path strings.
pub trait FileBackend {
    fn read(&self, path: &str, out: &mut [u8]) -> Result<usize, FileError>;
    fn write(&self, path: &str, data: &[u8]) -> Result<(), FileError>;
    fn delete(&self, path: &str) -> Result<(), FileError>;
    fn exists(&self, path: &str) -> Result<bool, FileError>;
    fn list(&self, dir: &str, out: &mut [String]) -> Result<usize, FileError>;
    fn metadata(&self, path: &str) -> Result<FileMetadata, FileError>;
}
#[cfg(not(feature = "std"))]
extern crate alloc;

#[cfg(feature = "std")]
use std::string::String;
#[cfg(not(feature = "std"))]
use alloc::string::String;
