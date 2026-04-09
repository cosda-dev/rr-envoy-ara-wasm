use crate::time::ClockSnapshot;

pub fn decay(score: f32, last_update_secs: u64, now: ClockSnapshot) -> f32 {
    // IPO deterministic decay (no exp in no_std core). Factor = 1 / (1 + k*t).
    let elapsed_secs = now.epoch_secs.saturating_sub(last_update_secs);
    let k = 0.0001_f32;
    let denom = 1.0 + k * (elapsed_secs as f32);
    if denom <= 0.0 {
        0.0
    } else {
        score / denom
    }
}
