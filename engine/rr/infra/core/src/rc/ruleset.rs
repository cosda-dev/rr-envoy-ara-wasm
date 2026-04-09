//! rc/ruleset.rs — Ruleset compiled from DIM snapshot.

use super::dim::DimSnapshot;

/// Compiled ruleset for one execution.
#[derive(Debug, Clone, Copy)]
pub struct Ruleset {
    pub ok: bool,
    pub energy_budget: u64, // max ticks
    pub allow_state_write: bool,
    pub require_audit: bool,
}

/// Compile from DIM — deterministic, no external IO.
pub fn compile(dim: &DimSnapshot) -> Ruleset {
    let level = dim.overlay.astc_level;
    Ruleset {
        ok: true,
        energy_budget: if level <= 2 { 10_000 } else { 2_000 },
        allow_state_write: level <= 3,
        require_audit: level >= 3,
    }
}

pub use compile as compile_ruleset;
