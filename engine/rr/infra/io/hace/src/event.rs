//! I/O event identifiers.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IoEventId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IoEventKind {
    Open,
    Close,
    Read,
    Write,
    Flush,
    Error,
}
