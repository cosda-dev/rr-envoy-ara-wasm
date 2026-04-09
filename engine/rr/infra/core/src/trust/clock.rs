pub use crate::time::ClockSnapshot;

impl ClockSnapshot {
    #[inline]
    pub const fn new(epoch_secs: u64) -> Self {
        Self { epoch_secs }
    }
}
