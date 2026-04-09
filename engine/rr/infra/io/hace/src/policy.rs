//! I/O policy and permission stubs.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IoPolicyId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IoPermission {
    Read,
    Write,
    Append,
    Execute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IoMode {
    Sync,
    Async,
    Stream,
}
