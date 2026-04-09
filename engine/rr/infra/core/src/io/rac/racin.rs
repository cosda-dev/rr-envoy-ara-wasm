//! RACIN (external inbound) helpers.

use super::core::{RacEnvelope, RacMode};

pub fn is_racin(env: &RacEnvelope) -> bool {
    env.header.mode == RacMode::Racin
}

pub fn anti_replay_window_ok(env: &RacEnvelope, now_ms: u64, window_ms: u64) -> bool {
    now_ms.saturating_sub(env.header.timestamp_ms) <= window_ms
}
