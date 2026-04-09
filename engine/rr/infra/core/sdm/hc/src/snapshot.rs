//! DIM snapshot hooks (placeholder).

pub type SnapshotId = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotError {
    Unsupported,
}

pub trait SnapshotStore {
    fn create_snapshot(&mut self) -> Result<SnapshotId, SnapshotError>;
    fn restore_snapshot(&mut self, _id: SnapshotId) -> Result<(), SnapshotError>;
}
