//! Native filesystem backend (std).

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use crate::backend::{FileBackend, FileError, FileMetadata};

pub struct NativeBackend {
    root: PathBuf,
}

impl NativeBackend {
    pub fn new(root: impl AsRef<Path>) -> Result<Self, FileError> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(&root).map_err(|_| FileError::Io)?;
        Ok(Self { root })
    }

    fn resolve(&self, path: &str) -> Result<PathBuf, FileError> {
        if path.contains("..") {
            return Err(FileError::InvalidPath);
        }
        Ok(self.root.join(path.trim_start_matches('/')))
    }
}

impl FileBackend for NativeBackend {
    fn read(&self, path: &str, out: &mut [u8]) -> Result<usize, FileError> {
        let full = self.resolve(path)?;
        let mut f = File::open(full).map_err(|_| FileError::NotFound)?;
        let n = f.read(out).map_err(|_| FileError::Io)?;
        Ok(n)
    }

    fn write(&self, path: &str, data: &[u8]) -> Result<(), FileError> {
        let full = self.resolve(path)?;
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).map_err(|_| FileError::Io)?;
        }
        let mut f = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(full)
            .map_err(|_| FileError::Io)?;
        f.write_all(data).map_err(|_| FileError::Io)?;
        f.flush().map_err(|_| FileError::Io)?;
        Ok(())
    }

    fn delete(&self, path: &str) -> Result<(), FileError> {
        let full = self.resolve(path)?;
        fs::remove_file(full).map_err(|_| FileError::Io)?;
        Ok(())
    }

    fn exists(&self, path: &str) -> Result<bool, FileError> {
        let full = self.resolve(path)?;
        Ok(full.exists())
    }

    fn list(&self, dir: &str, out: &mut [String]) -> Result<usize, FileError> {
        let full = self.resolve(dir)?;
        let mut count = 0;
        let entries = fs::read_dir(full).map_err(|_| FileError::Io)?;
        for entry in entries {
            if count >= out.len() {
                break;
            }
            let entry = entry.map_err(|_| FileError::Io)?;
            if let Some(name) = entry.file_name().to_str() {
                out[count] = name.to_string();
                count += 1;
            }
        }
        Ok(count)
    }

    fn metadata(&self, path: &str) -> Result<FileMetadata, FileError> {
        let full = self.resolve(path)?;
        let md = fs::metadata(full).map_err(|_| FileError::Io)?;
        Ok(FileMetadata {
            size_bytes: md.len(),
            readonly: md.permissions().readonly(),
        })
    }
}
