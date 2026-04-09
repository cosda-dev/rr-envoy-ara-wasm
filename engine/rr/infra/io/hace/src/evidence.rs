//! Evidence and ledger references for I/O.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AlrRef(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EvidenceHash(pub [u8; 32]);
