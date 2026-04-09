//! Native filesystem log adapter (std).

use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::vec::Vec;

use crate::entry::{LogHeader, LogId};
use crate::store::{LogError, LogStore};

pub struct NativeLog {
    root: PathBuf,
    next_id: LogId,
}

impl NativeLog {
    pub fn new(root: impl AsRef<Path>) -> Result<Self, LogError> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(&root).map_err(|_| LogError::Io)?;
        Ok(Self { root, next_id: 1 })
    }

    fn path_for_id(&self, id: LogId) -> PathBuf {
        self.root.join(format!("{:016x}.log", id))
    }
}

impl LogStore for NativeLog {
    fn append(&mut self, header: LogHeader, payload: &[u8]) -> Result<LogId, LogError> {
        let id = if header.id == 0 { self.next_id } else { header.id };
        let path = self.path_for_id(id);
        let mut f = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(path)
            .map_err(|_| LogError::Io)?;
        f.write_all(&header.id.to_le_bytes()).map_err(|_| LogError::Io)?;
        f.write_all(&[header.kind as u8]).map_err(|_| LogError::Io)?;
        f.write_all(payload).map_err(|_| LogError::Io)?;
        f.flush().map_err(|_| LogError::Io)?;
        if header.id == 0 {
            self.next_id += 1;
        }
        Ok(id)
    }

    fn read(&mut self, id: LogId, out: &mut [u8]) -> Result<usize, LogError> {
        let path = self.path_for_id(id);
        let mut f = OpenOptions::new()
            .read(true)
            .open(path)
            .map_err(|_| LogError::NotFound)?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf).map_err(|_| LogError::Io)?;
        if buf.len() < 9 {
            return Err(LogError::Corrupt);
        }
        let payload = &buf[9..];
        if out.len() < payload.len() {
            return Err(LogError::Corrupt);
        }
        out[..payload.len()].copy_from_slice(payload);
        Ok(payload.len())
    }
}
