//! Storage Provider Interface (SPI) for Rockbase core.

use core::ffi::c_void;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    NotFound,
    BufferTooSmall,
    ProviderFailure,
}

pub type ReadFn = fn(
    ctx: *mut c_void,
    key: &[u8],
    out: &mut [u8],
) -> Result<usize, Error>;

pub type WriteFn = fn(ctx: *mut c_void, key: &[u8], value: &[u8]) -> Result<(), Error>;

#[derive(Clone, Copy)]
pub struct StorageProvider {
    ctx: *mut c_void,
    read: ReadFn,
    write: WriteFn,
}

impl StorageProvider {
    pub const fn new(ctx: *mut c_void, read: ReadFn, write: WriteFn) -> Self {
        Self { ctx, read, write }
    }

    pub fn read(&self, key: &[u8], out: &mut [u8]) -> Result<usize, Error> {
        (self.read)(self.ctx, key, out)
    }

    pub fn write(&self, key: &[u8], value: &[u8]) -> Result<(), Error> {
        (self.write)(self.ctx, key, value)
    }
}
