//! dim_builder.rs — DIM (Data ID Matrix) snapshot builder.
//!
//! Sprint 1: Full DIM snapshot construction.
//! DIM snapshot captures execution context state BEFORE execute_logic runs.
//! Used by: ruleset_compiler, APA mint, CAEM IPO binding.
//!
//! DIM layers:
//!   core:     identity + tick + actor
//!   overlay:  input_feh + astc snapshot
//!   delta:    state changes during execution (post-execute)

use crate::astc_validator::Astc;
use crate::hash::feh_of_bytes;

// ── DIM Snapshot ──────────────────────────────────────────────────────────────

/// DIM Core — immutable identity snapshot.
#[derive(Debug, Clone, Copy)]
pub struct DimCore {
    pub snapshot_id:  u64,       // monotonic, unique per execution
    pub actor_id:     u64,
    pub dna_id_hash:  [u8; 32],  // FEH of dna_id string
    pub tick:         u64,
    pub rc_frame_hash:[u8; 32],  // FEH of rc_frame_id
}

/// DIM Overlay — context at execution entry point.
#[derive(Debug, Clone, Copy)]
pub struct DimOverlay {
    pub input_feh:       [u8; 32],   // FEH of input payload
    pub astc_level:      u8,
    pub astc_weight_x100:u8,
    pub astc_nonce:      [u8; 16],
    pub authority_path:  AuthorityPath,
}

/// Which authority path was used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorityPath {
    Direct,          // actor → kernel (no delegation)
    Delegated,       // actor → delegate → kernel
    Federated,       // cross-ARE federation
}

/// DIM Delta — state diff after execution (filled by post-execute hook).
#[derive(Debug, Clone, Copy)]
pub struct DimDelta {
    pub output_feh:     [u8; 32],
    pub energy_consumed: u64,       // ScheduleTick units
    pub state_changed:  bool,
    pub exit_code:      u8,
}

/// Full DIM Snapshot = Core + Overlay + optional Delta.
#[derive(Debug, Clone, Copy)]
pub struct DimSnapshot {
    pub core:    DimCore,
    pub overlay: DimOverlay,
    pub delta:   Option<DimDelta>,  // None until post_execute fills it
    /// Snapshot hash = FEH(core || overlay) — immutable after build.
    pub snapshot_hash: [u8; 32],
}

// ── Builder ───────────────────────────────────────────────────────────────────

static SNAPSHOT_SEQ: core::sync::atomic::AtomicU64 =
    core::sync::atomic::AtomicU64::new(1);

/// Build DIM snapshot from ASTC + input_feh + DNA identifiers.
/// Called by kernel_execute BEFORE rc_load.
pub fn build(
    astc:         &Astc,
    input_feh:    [u8; 32],
    dna_id:       &str,
    rc_frame_id:  &str,
) -> DimSnapshot {
    let snapshot_id = SNAPSHOT_SEQ.fetch_add(1, core::sync::atomic::Ordering::Relaxed);

    let dna_id_hash   = feh_of_bytes(dna_id.as_bytes());
    let rc_frame_hash = feh_of_bytes(rc_frame_id.as_bytes());

    let core = DimCore {
        snapshot_id,
        actor_id:     astc.actor_id,
        dna_id_hash,
        tick:         astc.tick,
        rc_frame_hash,
    };

    let overlay = DimOverlay {
        input_feh,
        astc_level:       astc.authority_level,
        astc_weight_x100: astc.asc_weight_x100,
        astc_nonce:       astc.nonce,
        authority_path:   AuthorityPath::Direct,  // Phase 2: detect delegation
    };

    // snapshot_hash = FEH(core_bytes || overlay_bytes)
    let snapshot_hash = hash_snapshot(&core, &overlay);

    DimSnapshot { core, overlay, delta: None, snapshot_hash }
}

/// Fill DIM delta after execute_logic returns.
pub fn fill_delta(
    snapshot:        &mut DimSnapshot,
    output_feh:      [u8; 32],
    energy_consumed: u64,
    exit_code:       u8,
) {
    snapshot.delta = Some(DimDelta {
        output_feh,
        energy_consumed,
        state_changed: true,
        exit_code,
    });
}

fn hash_snapshot(core: &DimCore, overlay: &DimOverlay) -> [u8; 32] {
    // Concatenate key fields for FEH
    let mut buf = [0u8; 80];
    buf[..8].copy_from_slice(&core.snapshot_id.to_le_bytes());
    buf[8..16].copy_from_slice(&core.actor_id.to_le_bytes());
    buf[16..48].copy_from_slice(&core.dna_id_hash);
    buf[48..80].copy_from_slice(&overlay.input_feh);
    feh_of_bytes(&buf)
}

// ── DIM-based ruleset ─────────────────────────────────────────────────────────

/// Dynamic ruleset compiled from DIM snapshot.
#[derive(Debug, Clone, Copy)]
pub struct Ruleset {
    pub constraints_ok:    bool,
    pub energy_budget:     u64,     // max ScheduleTick units allowed
    pub allow_state_write: bool,
    pub require_audit:     bool,
}

/// Compile Ruleset from DIM snapshot.
/// Phase 1: static defaults. Phase 2: query RC registry by dna+rc_frame.
pub fn compile_ruleset(dim: &DimSnapshot) -> Ruleset {
    // Default rules based on authority level
    let level = dim.overlay.astc_level;
    Ruleset {
        constraints_ok:    true,
        energy_budget:     if level <= 2 { 10_000 } else { 1_000 },
        allow_state_write: level <= 3,
        require_audit:     level >= 3,
    }
}
