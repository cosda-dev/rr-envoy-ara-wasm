//! rc_executor.rs — RC (Rule Contract) execution engine.
//!
//! Sprint 1: RC Frame load + Ruleset bind + execute_logic invocation.
//!
//! RC Pipeline:
//!   rc_loader → rc_frame (sealed, versioned)
//!   rc_binder → attach DIM snapshot + Ruleset
//!   rc_run    → invoke dna.execute_logic(input) under RC envelope
//!   rc_seal   → produce RcResult (immutable after seal)
//!
//! Design:
//!   - RC Frame is SEALED (immutable after load)
//!   - RC execution is deterministic (no ambient state)
//!   - Energy metering via Ruleset.energy_budget

use rr_infra_dna::master_trait::RoyalPartnerDNA;
use crate::dim_builder::{DimSnapshot, Ruleset, fill_delta};
use crate::hash::feh_of_bytes;

// ── RC Frame ──────────────────────────────────────────────────────────────────

/// Sealed RC Frame — loaded from SDM registry.
#[derive(Debug, Clone, Copy)]
pub struct RcFrame {
    pub id:           &'static str,
    pub version:      &'static str,
    pub owner:        &'static str,   // e.g. "ao.finance"
    pub sealed:       bool,
    pub frame_hash:   [u8; 32],       // FEH of id+version+owner
    pub contract_type: RcContractType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RcContractType {
    Ownership,
    Governance,
    Trade,
    Service,
}

impl RcFrame {
    pub fn new(id: &'static str, version: &'static str, owner: &'static str) -> Self {
        let mut buf = [0u8; 64];
        let id_b = id.as_bytes();
        let ver_b = version.as_bytes();
        let n = id_b.len().min(32);
        buf[..n].copy_from_slice(&id_b[..n]);
        let m = ver_b.len().min(16);
        buf[32..32+m].copy_from_slice(&ver_b[..m]);
        Self {
            id, version, owner,
            sealed: true,
            frame_hash: feh_of_bytes(&buf),
            contract_type: RcContractType::Service,
        }
    }
}

// ── RC Registry (stub — Phase 2: SDM lookup) ─────────────────────────────────

/// Static registry entry.
struct RegistryEntry {
    id:    &'static str,
    frame: RcFrame,
}

/// Static registry — add entries at startup.
/// Phase 2: replace with SDM distributed registry.
static REGISTRY: &[RegistryEntry] = &[
    RegistryEntry {
        id: "rc.claude.compute.v1",
        frame: RcFrame {
            id: "rc.claude.compute.v1", version: "1.0", owner: "ao.anthropic",
            sealed: true, frame_hash: [0u8; 32], contract_type: RcContractType::Service,
        },
    },
    RegistryEntry {
        id: "rc.default.v1",
        frame: RcFrame {
            id: "rc.default.v1", version: "1.0", owner: "ao.rr",
            sealed: true, frame_hash: [0u8; 32], contract_type: RcContractType::Service,
        },
    },
];

/// Load RC Frame by id.
pub fn rc_loader(rc_frame_id: &str) -> Option<RcFrame> {
    for entry in REGISTRY {
        if entry.id == rc_frame_id {
            return Some(entry.frame);
        }
    }
    // Phase 2: SDM registry query
    // Fallback: default frame
    Some(RcFrame::new(rc_frame_id, "0.1", "ao.rr"))
}

// ── RC Execution Result ───────────────────────────────────────────────────────

/// Result of RC execution — immutable after seal.
#[derive(Debug)]
pub struct RcResult<O> {
    pub output:          O,
    pub dim_snapshot_id: u64,
    pub energy_used:     u64,
    pub rc_frame_id:     &'static str,
    pub sealed:          bool,
}

/// Error during RC execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RcError {
    FrameNotFound,
    FrameNotSealed,
    RulesetViolation,
    EnergyBudgetExceeded,
    ExecutionFailed,     // execute_logic returned Err
    StateWriteDenied,
}

// ── RC Executor ───────────────────────────────────────────────────────────────

/// Execute DNA logic under RC envelope.
///
/// Steps:
///   1. Load RC frame
///   2. Verify frame is sealed
///   3. Check ruleset constraints
///   4. Invoke dna.execute_logic(input) under energy budget
///   5. Fill DIM delta
///   6. Seal RcResult
pub fn rc_run<D>(
    dna:    &D,
    input:  &D::In,
    dim:    &mut DimSnapshot,
    ruleset: &Ruleset,
) -> Result<RcResult<D::Out>, RcError>
where
    D: RoyalPartnerDNA,
{
    // 1. Load RC frame
    let frame = rc_loader(dna.rc_frame_id())
        .ok_or(RcError::FrameNotFound)?;

    // 2. Sealed check
    if !frame.sealed {
        return Err(RcError::FrameNotSealed);
    }

    // 3. Ruleset constraints
    if !ruleset.constraints_ok {
        return Err(RcError::RulesetViolation);
    }

    // 4. Energy tracking start
    let tick_start = current_tick();

    // 5. Execute logic — SOLE INVOCATION POINT
    let output = dna.execute_logic(input)
        .map_err(|_| RcError::ExecutionFailed)?;

    // 6. Energy consumed
    let energy_used = current_tick().saturating_sub(tick_start);
    if energy_used > ruleset.energy_budget {
        return Err(RcError::EnergyBudgetExceeded);
    }

    // 7. Fill DIM delta
    let output_feh = crate::hash::feh_of_bytes(output.as_ref());
    fill_delta(dim, output_feh, energy_used, 0);

    // 8. Seal result
    Ok(RcResult {
        output,
        dim_snapshot_id: dim.core.snapshot_id,
        energy_used,
        rc_frame_id: frame.id,
        sealed: true,
    })
}

fn current_tick() -> u64 { 0 } // Phase 2: atd::time::ScheduleTick
