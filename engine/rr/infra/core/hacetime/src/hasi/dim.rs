//! DIM snapshot surface for HASI.

pub trait DimSnapshotSource {
    fn dim_snapshot(&self) -> &[u8];
    fn ruleset(&self) -> &[u8];
}
