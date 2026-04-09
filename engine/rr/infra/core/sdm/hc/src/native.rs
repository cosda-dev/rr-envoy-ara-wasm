//! Native HC adapter (std).

use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::string::String;

use crate::composite::{CompositeStore, HcError};
use crate::snapshot::{SnapshotError, SnapshotId, SnapshotStore};

pub struct NativeHc {
    root: PathBuf,
    snapshot_counter: SnapshotId,
}

impl NativeHc {
    pub fn new(root: impl AsRef<Path>) -> Result<Self, HcError> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(&root).map_err(|_| HcError::Io)?;
        Ok(Self {
            root,
            snapshot_counter: 1,
        })
    }

    fn path_for_key(&self, key: &[u8]) -> PathBuf {
        let name = hex_encode(key);
        self.root.join(name)
    }
}

impl CompositeStore for NativeHc {
    fn put(&mut self, key: &[u8], value: &[u8]) -> Result<(), HcError> {
        let path = self.path_for_key(key);
        let mut f = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(path)
            .map_err(|_| HcError::Io)?;
        f.write_all(value).map_err(|_| HcError::Io)?;
        f.flush().map_err(|_| HcError::Io)?;
        Ok(())
    }

    fn get(&mut self, key: &[u8], out: &mut [u8]) -> Result<usize, HcError> {
        let path = self.path_for_key(key);
        let mut f = OpenOptions::new()
            .read(true)
            .open(path)
            .map_err(|_| HcError::NotFound)?;
        let n = f.read(out).map_err(|_| HcError::Io)?;
        Ok(n)
    }
}

impl SnapshotStore for NativeHc {
    fn create_snapshot(&mut self) -> Result<SnapshotId, SnapshotError> {
        let id = self.snapshot_counter;
        self.snapshot_counter += 1;
        Ok(id)
    }

    fn restore_snapshot(&mut self, _id: SnapshotId) -> Result<(), SnapshotError> {
        Err(SnapshotError::Unsupported)
    }
}

fn hex_encode(input: &[u8]) -> String {
    const LUT: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(input.len() * 2);
    for &b in input {
        out.push(LUT[(b >> 4) as usize] as char);
        out.push(LUT[(b & 0x0f) as usize] as char);
    }
    out
}
