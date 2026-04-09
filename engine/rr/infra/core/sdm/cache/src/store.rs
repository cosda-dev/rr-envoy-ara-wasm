//! Cache store trait.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheError {
    NotFound,
    Full,
    Io,
}

pub trait CacheStore {
    fn put(&mut self, key: &[u8], value: &[u8]) -> Result<(), CacheError>;
    fn get(&mut self, key: &[u8], out: &mut [u8]) -> Result<usize, CacheError>;
    fn del(&mut self, key: &[u8]) -> Result<(), CacheError>;
}
