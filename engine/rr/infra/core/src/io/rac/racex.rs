//! RACEX (outbound) helpers.

use super::core::{RacEnvelope, RacMode};

pub fn is_racex(env: &RacEnvelope) -> bool {
    env.header.mode == RacMode::Racex
}

pub fn should_retry(idempotent: bool, attempt: u8, max_attempt: u8) -> bool {
    idempotent && attempt < max_attempt
}
