//! Native filesystem cache adapter (std).

use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::string::String;

use crate::store::{CacheError, CacheStore};

fn hex_encode(input: &[u8]) -> String {
    const LUT: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(input.len() * 2);
    for &b in input {
        out.push(LUT[(b >> 4) as usize] as char);
        out.push(LUT[(b & 0x0f) as usize] as char);
    }
    out
}

pub struct NativeCache {
    root: PathBuf,
}

impl NativeCache {
    pub fn new(root: impl AsRef<Path>) -> Result<Self, CacheError> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(&root).map_err(|_| CacheError::Io)?;
        Ok(Self { root })
    }

    fn path_for_key(&self, key: &[u8]) -> PathBuf {
        let name = hex_encode(key);
        self.root.join(name)
    }
}

impl CacheStore for NativeCache {
    fn put(&mut self, key: &[u8], value: &[u8]) -> Result<(), CacheError> {
        let path = self.path_for_key(key);
        let mut f = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(path)
            .map_err(|_| CacheError::Io)?;
        f.write_all(value).map_err(|_| CacheError::Io)?;
        f.flush().map_err(|_| CacheError::Io)?;
        Ok(())
    }

    fn get(&mut self, key: &[u8], out: &mut [u8]) -> Result<usize, CacheError> {
        let path = self.path_for_key(key);
        let mut f = OpenOptions::new()
            .read(true)
            .open(path)
            .map_err(|_| CacheError::NotFound)?;
        let n = f.read(out).map_err(|_| CacheError::Io)?;
        Ok(n)
    }

    fn del(&mut self, key: &[u8]) -> Result<(), CacheError> {
        let path = self.path_for_key(key);
        fs::remove_file(path).map_err(|_| CacheError::Io)?;
        Ok(())
    }
}
