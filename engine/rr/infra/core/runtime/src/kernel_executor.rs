//! kernel_executor.rs — Sprint 1: Full pipeline using all 4 engines.
//!
//! THE ONLY VALID EXECUTION PATH:
//!   CKA adapter → kernel_execute(dna, input, astc) → Apa/PlAnchor
//!
//! Pipeline:
//!   astc_validator  → validate caller ASTC
//!   dim_builder     → snapshot execution context
//!   rc_executor     → load RC frame + run execute_logic
//!   apa_emitter     → mint APA bundle + emit to PL

use rr_infra_dna::master_trait::RoyalPartnerDNA;
use crate::astc_validator::{Astc, AstcResult, validate as astc_validate};
use crate::dim_builder::{build as dim_build, compile_ruleset};
use crate::rc_executor::{rc_run, RcError};
use crate::apa_emitter::{build_pre, build_exec, build_post, mint_and_emit, PlAnchor, ApaBundle};
use crate::evidence::emit_violation;

// ── Error ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelError {
    AstcInvalid(AstcResult),
    RulesetViolation,
    RcFrameNotFound,
    RcFrameNotSealed,
    EnergyBudgetExceeded,
    ExecutionFailed,
}

impl From<RcError> for KernelError {
    fn from(e: RcError) -> Self {
        match e {
            RcError::FrameNotFound        => KernelError::RcFrameNotFound,
            RcError::FrameNotSealed       => KernelError::RcFrameNotSealed,
            RcError::RulesetViolation     => KernelError::RulesetViolation,
            RcError::EnergyBudgetExceeded => KernelError::EnergyBudgetExceeded,
            RcError::ExecutionFailed      => KernelError::ExecutionFailed,
            RcError::StateWriteDenied     => KernelError::RulesetViolation,
        }
    }
}

// ── Output ────────────────────────────────────────────────────────────────────

/// Full output of a successful kernel execution.
pub struct KernelOutput<O> {
    pub output:    O,
    pub apa:       ApaBundle,
    pub pl_anchor: PlAnchor,
}

// ── kernel_execute ────────────────────────────────────────────────────────────

/// **THE ONLY VALID EXECUTION PATH.**
///
/// Partners never call `execute_logic` directly.
/// CKA adapter calls this function.
///
/// Pipeline (Sprint 1):
///   1. astc_validator::validate()
///   2. dim_builder::build()
///   3. dim_builder::compile_ruleset()
///   4. rc_executor::rc_run()  → calls dna.execute_logic()
///   5. apa_emitter::mint_and_emit()
pub fn kernel_execute<D>(
    dna:   &D,
    input: &D::In,
    astc:  &Astc,
) -> Result<KernelOutput<D::Out>, KernelError>
where
    D: RoyalPartnerDNA,
{
    let tick_start = current_tick();

    // ── Step 1: ASTC Validate ────────────────────────────────────────────
    let result = astc_validate(astc, &dna.required_astc(), tick_start);
    if !result.is_valid() {
        emit_violation(dna.dna_id(), "ASTC_INVALID");
        return Err(KernelError::AstcInvalid(result));
    }
    let checks_passed: u8 = 0b0111; // L0+L1+L2 passed (L3 TEE if required)

    // ── Step 2: DIM Build ────────────────────────────────────────────────
    let input_feh = crate::hash::feh_of_bytes(input.as_ref());
    let mut dim = dim_build(astc, input_feh, dna.dna_id(), dna.rc_frame_id());

    // ── Step 3: Ruleset Compile ──────────────────────────────────────────
    let ruleset = compile_ruleset(&dim);

    // ── Step 4: Pre-evidence capture ─────────────────────────────────────
    let pre = build_pre(astc, &dim);

    // ── Step 5: RC Execute → execute_logic ──────────────────────────────
    let rc_result = rc_run(dna, input, &mut dim, &ruleset)
        .map_err(KernelError::from)?;

    // ── Step 6: Exec + Post evidence ─────────────────────────────────────
    let exec = build_exec(
        rc_result.rc_frame_id,
        rc_result.energy_used,
        tick_start,
        checks_passed,
    );
    let post = build_post(&dim, 0);

    // ── Step 7: APA Mint + PL emit ───────────────────────────────────────
    let (apa, pl_anchor) = mint_and_emit(pre, exec, post);

    Ok(KernelOutput {
        output: rc_result.output,
        apa,
        pl_anchor,
    })
}

// ── Re-export Astc for CKA adapter convenience ───────────────────────────────
pub use crate::astc_validator::Astc;

fn current_tick() -> u64 { 0 } // Phase 2: atd::time::ScheduleTick
