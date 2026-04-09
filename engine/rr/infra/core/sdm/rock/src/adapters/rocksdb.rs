//! RocksDB adapter (std).

#[cfg(all(feature = "rocksdb", feature = "std"))]
use rocksdb::{Options, DB};

#[cfg(all(feature = "rocksdb", feature = "std"))]
use crate::spi::{Error, ReadFn, StorageProvider, WriteFn};

#[cfg(all(feature = "rocksdb", feature = "std"))]
use core::ffi::c_void;

#[cfg(all(feature = "rocksdb", feature = "std"))]
pub struct RocksDbAdapter {
    db: DB,
}

#[cfg(all(feature = "rocksdb", feature = "std"))]
impl RocksDbAdapter {
    pub fn open(path: &str) -> Result<Self, Error> {
        let mut opts = Options::default();
        opts.create_if_missing(true);
        let db = DB::open(&opts, path).map_err(|_| Error::ProviderFailure)?;
        Ok(Self { db })
    }

    pub fn into_provider(self) -> StorageProvider {
        let boxed = Box::new(self);
        let ctx = Box::into_raw(boxed) as *mut c_void;
        StorageProvider::new(ctx, read_impl, write_impl)
    }

    pub unsafe fn drop_provider(ctx: *mut c_void) {
        if !ctx.is_null() {
            drop(Box::from_raw(ctx as *mut RocksDbAdapter));
        }
    }
}

#[cfg(all(feature = "rocksdb", feature = "std"))]
fn read_impl(ctx: *mut c_void, key: &[u8], out: &mut [u8]) -> Result<usize, Error> {
    if ctx.is_null() {
        return Err(Error::ProviderFailure);
    }
    let adapter = unsafe { &*(ctx as *const RocksDbAdapter) };
    let value = adapter
        .db
        .get(key)
        .map_err(|_| Error::ProviderFailure)?;
    match value {
        Some(bytes) => {
            if out.len() < bytes.len() {
                return Err(Error::BufferTooSmall);
            }
            out[..bytes.len()].copy_from_slice(&bytes);
            Ok(bytes.len())
        }
        None => Err(Error::NotFound),
    }
}

#[cfg(all(feature = "rocksdb", feature = "std"))]
fn write_impl(ctx: *mut c_void, key: &[u8], value: &[u8]) -> Result<(), Error> {
    if ctx.is_null() {
        return Err(Error::ProviderFailure);
    }
    let adapter = unsafe { &*(ctx as *const RocksDbAdapter) };
    adapter
        .db
        .put(key, value)
        .map_err(|_| Error::ProviderFailure)
}

#[cfg(not(all(feature = "rocksdb", feature = "std")))]
compile_error!("rocksdb adapter requires features: rocksdb + std");
