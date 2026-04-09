//! RACI (intra-node) helpers.

use super::core::{RacEnvelope, RacMode};

pub fn is_raci(env: &RacEnvelope) -> bool {
    env.header.mode == RacMode::Raci
}

pub fn is_same_rna(env: &RacEnvelope) -> bool {
    env.routing.src.rna == env.routing.dst.rna
}
