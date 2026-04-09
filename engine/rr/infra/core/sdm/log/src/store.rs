//! Append-only log store trait.

use crate::entry::{LogHeader, LogId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogError {
    Io,
    Corrupt,
    NotFound,
}

pub trait LogStore {
    fn append(&mut self, header: LogHeader, payload: &[u8]) -> Result<LogId, LogError>;
    fn read(&mut self, id: LogId, out: &mut [u8]) -> Result<usize, LogError>;
}
