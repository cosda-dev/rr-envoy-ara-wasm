//! rc/executor.rs — RC Frame load + execute_logic invocation.
//! THE ONLY place execute_logic is called.

use super::dim::{fill_delta, DimSnapshot};
use super::ruleset::Ruleset;

/// Sealed RC Frame.
#[derive(Debug, Clone, Copy)]
pub struct RcFrame {
    pub id: &'static str,
    pub owner: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RcError {
    FrameNotFound,
    RulesetViolation,
    EnergyExceeded,
    ExecutionFailed,
}

/// Result of rc_run.
pub struct RcResult<O> {
    pub output: O,
    pub energy_ticks: u64,
    pub frame_id: &'static str,
}

/// Static registry (Phase 1).
const REGISTRY: &[RcFrame] = &[
    RcFrame {
        id: "rc.default.v1",
        owner: "ao.rr",
    },
    RcFrame {
        id: "rc.claude.compute.v1",
        owner: "ao.anthropic",
    },
    RcFrame {
        id: "rc.finance.transfer.v1",
        owner: "ao.finance",
    },
];

pub fn rc_loader(id: &str) -> Option<RcFrame> {
    for f in REGISTRY {
        if f.id == id {
            return Some(*f);
        }
    }
    Some(RcFrame {
        id: "rc.default.v1",
        owner: "ao.rr",
    }) // fallback
}

/// Execute logic under RC envelope.
/// `execute_fn` = dna.execute_logic — passed as closure by CKA adapter.
pub fn rc_run<O, E, F>(
    rc_id: &str,
    dim: &mut DimSnapshot,
    ruleset: &Ruleset,
    execute_fn: F,
) -> Result<RcResult<O>, RcError>
where
    F: FnOnce() -> Result<O, E>,
    O: AsRef<[u8]>,
{
    let frame = rc_loader(rc_id).ok_or(RcError::FrameNotFound)?;
    if !ruleset.ok {
        return Err(RcError::RulesetViolation);
    }

    let tick_start = rc_tick(dim.core.tick);
    let output = execute_fn().map_err(|_| RcError::ExecutionFailed)?;
    let tick_end = rc_tick(tick_start.saturating_add(output.as_ref().len() as u64 + 1));
    let mut energy = tick_end.saturating_sub(tick_start);
    if energy == 0 {
        // no_std fallback: deterministic synthetic metering from output bytes.
        energy = synthetic_energy(output.as_ref());
    }

    if energy > ruleset.energy_budget {
        return Err(RcError::EnergyExceeded);
    }

    // Build output_feh (XOR-fold over output bytes)
    let mut feh = [0u8; 32];
    for (i, &b) in output.as_ref().iter().enumerate() {
        feh[i % 32] ^= b.wrapping_add(i as u8);
    }
    fill_delta(dim, feh, energy, 0);

    Ok(RcResult {
        output,
        energy_ticks: energy,
        frame_id: frame.id,
    })
}

#[inline]
fn synthetic_energy(output: &[u8]) -> u64 {
    let mut fold = 0u64;
    for (i, b) in output.iter().enumerate() {
        fold = fold
            .wrapping_add(*b as u64)
            .wrapping_add((i as u64) & 0x3f);
    }
    (output.len() as u64).saturating_add(1).saturating_add(fold & 0xff)
}

#[inline]
fn rc_tick(seed: u64) -> u64 {
    #[cfg(feature = "std_stub")]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        let base = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_micros())
            .unwrap_or(0);
        let base = if base > u64::MAX as u128 {
            u64::MAX
        } else {
            base as u64
        };
        return base.saturating_add(seed & 0xff);
    }
    #[cfg(not(feature = "std_stub"))]
    {
        seed
    }
}
