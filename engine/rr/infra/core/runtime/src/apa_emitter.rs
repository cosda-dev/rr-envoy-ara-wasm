//! apa_emitter.rs — APA (Authority Proof Artifact) mint + emit pipeline.
//!
//! Sprint 1: Full APA construction + ALR emission + ring buffer → PL.
//!
//! APA = BCA_Record + evidence chain signed by hacetime.
//! Components:
//!   pre_evidence:  manifest_hash + input_feh + astc_snapshot + tick_start
//!   exec_evidence: trace_id + energy + authority_checks + rc_frame + tick_range
//!   post_evidence: exit_code + output_feh + state_delta_hash + tick_end
//!   chain:         Merkle root = SHA256(pre || exec || post)
//!   signature:     ed25519 over chain root (Phase 2)

use crate::astc_validator::Astc;
use crate::dim_builder::DimSnapshot;
use crate::hash::feh_of_bytes;
use crate::evidence::AlrRef;

// ── Evidence components ───────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy)]
pub struct PreEvidence {
    pub input_feh:        [u8; 32],
    pub astc_level:       u8,
    pub astc_weight_x100: u8,
    pub dim_snapshot_id:  u64,
    pub tick_start:       u64,
}

#[derive(Debug, Clone, Copy)]
pub struct ExecEvidence {
    pub trace_id:         u64,        // unique per execution
    pub energy_consumed:  u64,        // ScheduleTick units
    pub rc_frame_id:      &'static str,
    pub authority_checks: u8,         // bitmask: L0|L1|L2|L3 passed
    pub tick_start:       u64,
    pub tick_end:         u64,
}

#[derive(Debug, Clone, Copy)]
pub struct PostEvidence {
    pub exit_code:        u8,
    pub output_feh:       [u8; 32],
    pub state_delta_hash: [u8; 32],
    pub tick_end:         u64,
}

/// Full APA evidence bundle.
#[derive(Debug, Clone, Copy)]
pub struct ApaBundle {
    pub pre:       PreEvidence,
    pub exec:      ExecEvidence,
    pub post:      PostEvidence,
    pub chain_root:[u8; 32],   // FEH(pre_hash || exec_hash || post_hash)
    pub signature: [u8; 64],   // ed25519 over chain_root (Phase 2: zeros)
}

/// Poly Ledger anchor reference.
#[derive(Debug, Clone, Copy)]
pub struct PlAnchor {
    pub alr_ref:    AlrRef,
    pub chain_root: [u8; 32],
    pub tick:       u64,
}

// ── Trace ID counter ──────────────────────────────────────────────────────────

static TRACE_SEQ: core::sync::atomic::AtomicU64 =
    core::sync::atomic::AtomicU64::new(1);

// ── Builder ───────────────────────────────────────────────────────────────────

/// Build PreEvidence from ASTC + DIM snapshot.
pub fn build_pre(astc: &Astc, dim: &DimSnapshot) -> PreEvidence {
    PreEvidence {
        input_feh:        dim.overlay.input_feh,
        astc_level:       astc.authority_level,
        astc_weight_x100: astc.asc_weight_x100,
        dim_snapshot_id:  dim.core.snapshot_id,
        tick_start:       astc.tick,
    }
}

/// Build ExecEvidence after execute_logic completes.
pub fn build_exec(
    rc_frame_id:     &'static str,
    energy_consumed: u64,
    tick_start:      u64,
    authority_checks_passed: u8, // bitmask
) -> ExecEvidence {
    let trace_id = TRACE_SEQ.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    ExecEvidence {
        trace_id,
        energy_consumed,
        rc_frame_id,
        authority_checks: authority_checks_passed,
        tick_start,
        tick_end: current_tick(),
    }
}

/// Build PostEvidence from DIM delta.
pub fn build_post(dim: &DimSnapshot, exit_code: u8) -> PostEvidence {
    let (output_feh, energy) = match dim.delta {
        Some(d) => (d.output_feh, d.energy_consumed),
        None    => ([0u8; 32], 0),
    };
    // state_delta_hash = FEH(dim_snapshot_hash || output_feh)
    let mut buf = [0u8; 64];
    buf[..32].copy_from_slice(&dim.snapshot_hash);
    buf[32..].copy_from_slice(&output_feh);
    let state_delta_hash = feh_of_bytes(&buf);

    PostEvidence {
        exit_code,
        output_feh,
        state_delta_hash,
        tick_end: current_tick(),
    }
}

/// Mint full APA bundle from pre + exec + post evidence.
/// chain_root = FEH(pre_hash || exec_hash || post_hash)
pub fn mint(
    pre:  PreEvidence,
    exec: ExecEvidence,
    post: PostEvidence,
) -> ApaBundle {
    let pre_hash  = hash_pre(&pre);
    let exec_hash = hash_exec(&exec);
    let post_hash = hash_post(&post);

    // Merkle chain root
    let mut buf = [0u8; 96];
    buf[..32].copy_from_slice(&pre_hash);
    buf[32..64].copy_from_slice(&exec_hash);
    buf[64..].copy_from_slice(&post_hash);
    let chain_root = feh_of_bytes(&buf);

    ApaBundle {
        pre, exec, post,
        chain_root,
        signature: [0u8; 64], // Phase 2: ed25519::sign(chain_root, private_key)
    }
}

// ── Emit to Poly Ledger ───────────────────────────────────────────────────────

/// Emit APA bundle to ring buffer → Poly Ledger.
/// Returns PlAnchor for downstream reference (CAEM, BCA, audit).
pub fn emit(apa: &ApaBundle) -> PlAnchor {
    let alr_ref = crate::evidence::push_apa(
        apa.exec.trace_id,       // use trace_id as actor proxy
        apa.exec.rc_frame_id,
        apa.pre.input_feh,
        apa.post.output_feh,
    );

    PlAnchor {
        alr_ref,
        chain_root: apa.chain_root,
        tick: apa.post.tick_end,
    }
}

/// Emit + return reference — convenience for kernel_execute.
pub fn mint_and_emit(
    pre:  PreEvidence,
    exec: ExecEvidence,
    post: PostEvidence,
) -> (ApaBundle, PlAnchor) {
    let apa = mint(pre, exec, post);
    let anchor = emit(&apa);
    (apa, anchor)
}

// ── Hash helpers ──────────────────────────────────────────────────────────────

fn hash_pre(p: &PreEvidence) -> [u8; 32] {
    let mut b = [0u8; 48];
    b[..32].copy_from_slice(&p.input_feh);
    b[32..40].copy_from_slice(&p.dim_snapshot_id.to_le_bytes());
    b[40..48].copy_from_slice(&p.tick_start.to_le_bytes());
    feh_of_bytes(&b)
}

fn hash_exec(e: &ExecEvidence) -> [u8; 32] {
    let mut b = [0u8; 24];
    b[..8].copy_from_slice(&e.trace_id.to_le_bytes());
    b[8..16].copy_from_slice(&e.energy_consumed.to_le_bytes());
    b[16..24].copy_from_slice(&e.tick_end.to_le_bytes());
    feh_of_bytes(&b)
}

fn hash_post(p: &PostEvidence) -> [u8; 32] {
    let mut b = [0u8; 64];
    b[..32].copy_from_slice(&p.output_feh);
    b[32..].copy_from_slice(&p.state_delta_hash);
    feh_of_bytes(&b)
}

fn current_tick() -> u64 { 0 } // Phase 2: atd::time
