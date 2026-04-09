#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClockSnapshot {
    pub epoch_secs: u64,
}

impl ClockSnapshot {
    #[inline]
    pub fn now(&self) -> u64 {
        self.epoch_secs
    }
}
