//! flatbase â€” Flat-file Key-Value store (no_std, SDM canonical)
//! Used for: global-hook-registry.sdb (hook manifest persistence)
//!
//! Design:
//!   - Record layout: [key_len: u16][key bytes][val_len: u32][val bytes]
//!   - Append-only write (no in-place update) â€” new record = new version
//!   - Read: linear scan from start, last record for a key wins
//!   - Compact: rewrite with only latest record per key (manual trigger)
//!
//! IPO pass-through:
//!   Input:  key (&[u8]) + value (&[u8])
//!   Process: encode â†’ append to file via FileBackend
//!   Output:  Ok(()) or FlatbaseError
//!
//! FIX: Temporary â€” no locking, single-writer assumed.
//! ERA5: Add advisory lock + WAL in P5 for concurrent access.

#![no_std]
extern crate alloc;

use alloc::vec::Vec;
use crate::sdm::file::backend::{FileBackend, FileError};

// â”€â”€ Error â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlatbaseError {
    Io(FileError),
    KeyTooLong,        // key > 65535 bytes
    ValueTooLong,      // value > 4GB
    RecordCorrupt,     // checksum mismatch (future)
    NotFound,
    BufferTooSmall,
}

impl From<FileError> for FlatbaseError {
    fn from(e: FileError) -> Self { FlatbaseError::Io(e) }
}

// â”€â”€ Record encoding â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
// Format: [MAGIC: 2][key_len: 2 LE][val_len: 4 LE][key bytes][val bytes]
const MAGIC: [u8; 2] = [0xFB, 0x01]; // Flatbase v1 magic
const HEADER_SIZE: usize = 8; // magic(2) + key_len(2) + val_len(4)

fn encode_record(key: &[u8], val: &[u8]) -> Result<Vec<u8>, FlatbaseError> {
    if key.len() > u16::MAX as usize { return Err(FlatbaseError::KeyTooLong); }
    let key_len = key.len() as u16;
    let val_len = val.len() as u32;
    let mut buf = Vec::with_capacity(HEADER_SIZE + key.len() + val.len());
    buf.extend_from_slice(&MAGIC);
    buf.extend_from_slice(&key_len.to_le_bytes());
    buf.extend_from_slice(&val_len.to_le_bytes());
    buf.extend_from_slice(key);
    buf.extend_from_slice(val);
    Ok(buf)
}

/// Scan a raw byte buffer and find the LAST record matching `target_key`.
/// Returns slice of value bytes within `data` (zero-copy).
pub fn scan_last<'a>(data: &'a [u8], target_key: &[u8]) -> Option<&'a [u8]> {
    let mut pos = 0usize;
    let mut found: Option<(usize, usize)> = None; // (val_start, val_end)

    while pos + HEADER_SIZE <= data.len() {
        if &data[pos..pos+2] != &MAGIC { break; } // corrupt or end
        let key_len = u16::from_le_bytes([data[pos+2], data[pos+3]]) as usize;
        let val_len = u32::from_le_bytes([
            data[pos+4], data[pos+5], data[pos+6], data[pos+7]
        ]) as usize;
        let key_start = pos + HEADER_SIZE;
        let val_start = key_start + key_len;
        let val_end   = val_start + val_len;
        if val_end > data.len() { break; } // truncated

        if &data[key_start..val_start] == target_key {
            found = Some((val_start, val_end)); // overwrite = last wins
        }

        pos = val_end;
    }

    found.map(|(s, e)| &data[s..e])
}

// â”€â”€ Flatbase store â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
pub struct Flatbase<'b, B: FileBackend> {
    backend: &'b B,
    path:    &'static str, // file path (e.g. "global-hook-registry.sdb")
}

impl<'b, B: FileBackend> Flatbase<'b, B> {
    pub fn new(backend: &'b B, path: &'static str) -> Self {
        Self { backend, path }
    }

    /// Append a key-value record (append-only, last-write-wins on read).
    pub fn put(&self, key: &[u8], val: &[u8]) -> Result<(), FlatbaseError> {
        let record = encode_record(key, val)?;
        // Read existing, append, write back (FIX: stream append in P5)
        let mut buf = alloc::vec![0u8; 64 * 1024]; // 64KB read buffer
        let existing_len = match self.backend.read(self.path, &mut buf) {
            Ok(n)  => n,
            Err(FileError::NotFound) => 0, // new file
            Err(e) => return Err(FlatbaseError::Io(e)),
        };
        let mut data = buf[..existing_len].to_vec();
        data.extend_from_slice(&record);
        self.backend.write(self.path, &data).map_err(Into::into)
    }

    /// Read last value for key. Returns None if not found.
    /// `out_buf`: caller-provided buffer for value bytes.
    pub fn get(&self, key: &[u8], out_buf: &mut Vec<u8>) -> Result<bool, FlatbaseError> {
        let mut buf = alloc::vec![0u8; 64 * 1024];
        let n = match self.backend.read(self.path, &mut buf) {
            Ok(n)  => n,
            Err(FileError::NotFound) => return Ok(false),
            Err(e) => return Err(FlatbaseError::Io(e)),
        };
        match scan_last(&buf[..n], key) {
            Some(val) => { out_buf.extend_from_slice(val); Ok(true) }
            None      => Ok(false),
        }
    }

    /// Delete key by writing a tombstone (zero-length value = deleted).
    pub fn delete(&self, key: &[u8]) -> Result<(), FlatbaseError> {
        self.put(key, &[]) // empty value = tombstone
    }

    /// Check if file exists and is non-empty.
    pub fn exists(&self) -> bool {
        self.backend.exists(self.path).unwrap_or(false)
    }

    /// Expose raw read for load_all() scanner in GlobalHookRegistry.
    pub fn backend_read(&self, buf: &mut [u8]) -> Result<usize, crate::sdm::file::backend::FileError> {
        match self.backend.read(self.path, buf) {
            Ok(n)  => Ok(n),
            Err(crate::sdm::file::backend::FileError::NotFound) => Ok(0),
            Err(e) => Err(e),
        }
    }
}
