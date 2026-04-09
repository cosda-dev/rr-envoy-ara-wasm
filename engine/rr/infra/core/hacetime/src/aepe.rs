//! AEPE hook surface for IPO pass-through settlement integration.

use crate::metering::AepSnapshot;

pub trait AepeHook {
    fn pre_lock(&mut self, snapshot: AepSnapshot);
    fn post_settle(&mut self, snapshot: AepSnapshot);
    fn on_passthrough(&mut self, snapshot: AepSnapshot, reason: &'static str);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AepeMode {
    PassThroughAudit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoopAepeHook {
    pub mode: AepeMode,
    pub passthrough_count: u64,
    pub last_snapshot: Option<AepSnapshot>,
    pub last_reason: Option<&'static str>,
}

impl Default for NoopAepeHook {
    fn default() -> Self {
        Self {
            mode: AepeMode::PassThroughAudit,
            passthrough_count: 0,
            last_snapshot: None,
            last_reason: None,
        }
    }
}

impl AepeHook for NoopAepeHook {
    #[inline]
    fn pre_lock(&mut self, snapshot: AepSnapshot) {
        self.last_snapshot = Some(snapshot);
    }

    #[inline]
    fn post_settle(&mut self, snapshot: AepSnapshot) {
        self.last_snapshot = Some(snapshot);
    }

    #[inline]
    fn on_passthrough(&mut self, snapshot: AepSnapshot, reason: &'static str) {
        self.passthrough_count = self.passthrough_count.saturating_add(1);
        self.last_snapshot = Some(snapshot);
        self.last_reason = Some(reason);
    }
}
