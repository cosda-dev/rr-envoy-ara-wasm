//! Buffer and cursor identifiers for I/O streams.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IoBufferId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IoCursor(pub u64);
