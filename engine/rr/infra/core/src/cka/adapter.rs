//! cka/adapter.rs — SOLE EXECUTION GATE: DNA → RC → APA.
//!
//! CKA decides: local execute vs RAC remote dispatch.
//! Partners NEVER call execute_logic directly.
//! All execution: execute_via_cka() → rc_run() → emit APA.

use crate::evidence::apa_emitter::mint_and_emit;
use crate::evidence::astc::{validate_astc, Astc, AstcRequired, AstcResult};
use crate::evidence::ring::push_violation;
use crate::rc::dim::{build_dim, DimSnapshot};
use crate::rc::executor::{rc_loader, rc_run, RcError};
use crate::rc::ruleset::compile_ruleset;

// ── Request / Response ────────────────────────────────────────────────────────

/// Input to CKA — encapsulates everything kernel needs.
pub struct CkaRequest<I: AsRef<[u8]>> {
    pub dna_id: &'static str,
    pub rc_frame_id: &'static str,
    pub astc: Astc,
    pub astc_req: AstcRequired,
    pub payload: I,
    /// Hint: prefer remote execution? CKA may override.
    pub hint_remote: bool,
}

/// Output from CKA.
pub enum CkaResponse<O: AsRef<[u8]>> {
    Ok { output: O, trace_id: u64 },
    Err(CkaError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CkaError {
    AstcInvalid(AstcResult),
    RcError(RcError),
    RoutingFailed,
}

// ── Static DNA registry (Phase 1) ─────────────────────────────────────────────

struct DnaEntry {
    id: &'static str,
    rc_frame_id: &'static str,
    astc_max_level: u8,
    astc_min_wt: u8, // × 100
}

const DNA_REGISTRY: &[DnaEntry] = &[
    DnaEntry {
        id: "claude.atom.v1",
        rc_frame_id: "rc.claude.compute.v1",
        astc_max_level: 2,
        astc_min_wt: 30,
    },
    DnaEntry {
        id: "finance.processor.v1",
        rc_frame_id: "rc.finance.transfer.v1",
        astc_max_level: 3,
        astc_min_wt: 40,
    },
];

fn resolve_dna(dna_id: &str) -> Option<&'static DnaEntry> {
    DNA_REGISTRY.iter().find(|e| e.id == dna_id)
}

// ── Route decision ────────────────────────────────────────────────────────────

fn should_route_remote(req_hint: bool, astc_level: u8) -> bool {
    // Phase 1: honour caller hint, but L0-L1 always local
    req_hint && astc_level > 1
}

// ── execute_via_cka ────────────────────────────────────────────────────────────

/// Execute DNA logic through CKA gate.
///
/// Steps:
///   1. Resolve DNA (static registry, Phase 2: SDM)
///   2. Validate ASTC (L0-L4)
///   3. Route: local | remote
///   4. Build DIM snapshot
///   5. Compile Ruleset
///   6. rc_run() → execute_fn closure calls dna.execute_logic()
///   7. mint_and_emit() → ApaBundle + PlAnchor
pub fn execute_via_cka<I, O, F>(
    req: CkaRequest<I>,
    execute_fn: F, // closure wrapping dna.execute_logic()
) -> CkaResponse<O>
where
    I: AsRef<[u8]>,
    O: AsRef<[u8]>,
    F: FnOnce() -> Result<O, ()>,
{
    // 1. DNA registry lookup
    let dna = match resolve_dna(req.dna_id) {
        Some(d) => d,
        None => {
            // unknown DNA — treat as default RC
            &DnaEntry {
                id: req.dna_id,
                rc_frame_id: "rc.default.v1",
                astc_max_level: req.astc_req.max_level,
                astc_min_wt: req.astc_req.min_weight_x100,
            }
        }
    };

    // Override req ASTC requirements from DNA registry
    let astc_req = AstcRequired {
        max_level: dna.astc_max_level,
        min_weight_x100: dna.astc_min_wt,
        tee_required: false,
        max_tick_drift: 100,
    };

    // 2. ASTC Validate
    let result = validate_astc(&req.astc, &astc_req, 0 /* Phase 2: tick */);
    if !result.is_valid() {
        push_violation(req.dna_id, req.astc.actor_id);
        return CkaResponse::Err(CkaError::AstcInvalid(result));
    }

    // 3. Route decision
    if should_route_remote(req.hint_remote, req.astc.authority_level) {
        return crate::io::rac::dispatch_remote(req, execute_fn);
    }

    // 4. DIM Build
    let input_feh = feh_compact(req.payload.as_ref());
    let mut dim = build_dim(
        req.astc.actor_id,
        req.astc.authority_level,
        req.astc.asc_weight_x100,
        &req.astc.nonce,
        input_feh,
        req.dna_id,
        0, // tick Phase 2
    );

    // 5. Ruleset
    let ruleset = compile_ruleset(&dim);

    // 6. RC Execute (sole execute_logic invocation)
    let rc_result = rc_run(
        req.rc_frame_id,
        &mut dim,
        &ruleset,
        execute_fn.map_err_unit(),
    );

    match rc_result {
        Ok(r) => {
            // 7. APA mint + emit
            let out_feh = feh_compact(r.output.as_ref());
            let (bundle, _anchor) = mint_and_emit(
                req.astc.actor_id,
                r.frame_id,
                input_feh,
                out_feh,
                r.energy_ticks,
                0, // tick Phase 2
            );
            CkaResponse::Ok {
                output: r.output,
                trace_id: bundle.trace_id,
            }
        }
        Err(e) => CkaResponse::Err(CkaError::RcError(e)),
    }
}

/// FEH compact — XOR-fold input bytes into [u8;32].
fn feh_compact(data: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, &b) in data.iter().enumerate() {
        out[i % 32] ^= b.wrapping_add(i as u8);
    }
    out
}

// Helper: convert FnOnce closure error type
trait MapErrUnit<O> {
    fn map_err_unit(self) -> impl FnOnce() -> Result<O, ()>;
}
impl<O, F: FnOnce() -> Result<O, ()>> MapErrUnit<O> for F {
    fn map_err_unit(self) -> impl FnOnce() -> Result<O, ()> {
        self
    }
}
