//! Composite storage trait.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HcError {
    Io,
    Invalid,
    NotFound,
}

pub trait CompositeStore {
    fn put(&mut self, key: &[u8], value: &[u8]) -> Result<(), HcError>;
    fn get(&mut self, key: &[u8], out: &mut [u8]) -> Result<usize, HcError>;
}
