//! astc_validator.rs — ASTC (Authority State Token + Context) validation engine.
//!
//! Sprint 1: Full validation pipeline.
//! Validates caller ASTC against DNA-declared AstcProfile before any RC execution.
//!
//! Layers:
//!   L0: authority_level ordinal check
//!   L1: ASC consensus weight check (HI+TI+PI+CI)
//!   L2: ed25519 signature verify (feature-gated)
//!   L3: TEE quote verify (optional, feature-gated)
//!   L4: tick freshness (replay protection)

use rr_infra_dna::master_trait::AstcProfile;

// ── ASTC runtime struct ───────────────────────────────────────────────────────

/// Full ASTC carried by every caller at runtime.
#[derive(Debug, Clone, Copy)]
pub struct Astc {
    pub actor_id:            u64,
    pub authority_level:     u8,        // 0=L0_root .. 5=L5_vibe
    pub asc_weight_x100:     u8,        // actual ASC weight × 100
    pub asc_weights:         AscWeights, // breakdown per authority type
    pub payload_hash:        [u8; 32],  // SHA256 of the input payload
    pub signature:           [u8; 64],  // ed25519 over payload_hash
    pub public_key:          [u8; 32],  // caller's ed25519 public key
    pub tick:                u64,       // ScheduleTick at call time
    pub tee_quote:           Option<TeeQuote>,
    pub nonce:               [u8; 16],  // replay protection nonce
}

/// ASC weight breakdown (sum should match asc_weight_x100).
#[derive(Debug, Clone, Copy, Default)]
pub struct AscWeights {
    pub hi_x100: u8,  // Human Intent
    pub ti_x100: u8,  // Technical
    pub pi_x100: u8,  // Physical
    pub ci_x100: u8,  // Civic
}

impl AscWeights {
    pub fn total_x100(&self) -> u8 {
        self.hi_x100
            .saturating_add(self.ti_x100)
            .saturating_add(self.pi_x100)
            .saturating_add(self.ci_x100)
    }
}

/// TEE attestation quote (SGX / SEV / TrustZone).
#[derive(Debug, Clone, Copy)]
pub struct TeeQuote {
    pub kind:  TeeKind,
    pub quote: &'static [u8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeeKind { Sgx, Sev, TrustZone }

// ── Validation result ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AstcResult {
    Valid,
    LevelInsufficient     { required: u8, got: u8 },
    WeightInsufficient    { required: u8, got: u8 },
    WeightBreakdownMismatch,     // breakdown sum ≠ asc_weight_x100
    SignatureInvalid,
    TeeRequired,
    TeeVerifyFailed,
    TickExpired           { current: u64, got: u64, max_drift: u64 },
    NonceReused,          // replay protection
}

impl AstcResult {
    pub fn is_valid(self) -> bool { matches!(self, AstcResult::Valid) }
}

// ── Validation config ─────────────────────────────────────────────────────────

/// Global ASTC validation config (set once at runtime init).
pub struct AstcValidatorConfig {
    /// Maximum ScheduleTick drift allowed (replay protection).
    pub max_tick_drift:      u64,
    /// Whether to verify ASC weight breakdown sum.
    pub verify_weight_breakdown: bool,
    /// Whether signature verification is enabled.
    pub verify_signature:    bool,
}

impl AstcValidatorConfig {
    pub const DEFAULT: Self = Self {
        max_tick_drift:           100,
        verify_weight_breakdown:  true,
        verify_signature:         false,  // Phase 2: true when ed25519 feature active
    };
}

static mut VALIDATOR_CONFIG: AstcValidatorConfig = AstcValidatorConfig::DEFAULT;

// ── Core validator ────────────────────────────────────────────────────────────

/// Validate caller ASTC against DNA-declared profile.
/// Called by kernel_execute before any RC load or execute_logic invocation.
pub fn validate(astc: &Astc, profile: &AstcProfile, current_tick: u64) -> AstcResult {
    // L0: authority level (lower ordinal = more privileged)
    let required = profile.min_level as u8;
    if astc.authority_level > required {
        return AstcResult::LevelInsufficient {
            required,
            got: astc.authority_level,
        };
    }

    // L1a: ASC weight total
    if astc.asc_weight_x100 < profile.min_asc_weight_x100 {
        return AstcResult::WeightInsufficient {
            required: profile.min_asc_weight_x100,
            got: astc.asc_weight_x100,
        };
    }

    // L1b: weight breakdown consistency
    let cfg = unsafe { &VALIDATOR_CONFIG };
    if cfg.verify_weight_breakdown {
        let sum = astc.asc_weights.total_x100();
        // allow ±2 rounding tolerance
        let diff = if sum > astc.asc_weight_x100 {
            sum - astc.asc_weight_x100
        } else {
            astc.asc_weight_x100 - sum
        };
        if diff > 2 {
            return AstcResult::WeightBreakdownMismatch;
        }
    }

    // L2: ed25519 signature (feature-gated)
    if cfg.verify_signature {
        let ok = crate::signature::verify(
            &astc.payload_hash,
            &astc.signature,
            &astc.public_key,
        );
        if !ok { return AstcResult::SignatureInvalid; }
    }

    // L3: TEE attestation
    if profile.tee_required {
        match astc.tee_quote {
            None => return AstcResult::TeeRequired,
            Some(q) => {
                if !crate::signature::verify_tpm_quote(q.quote) {
                    return AstcResult::TeeVerifyFailed;
                }
            }
        }
    }

    // L4: Tick freshness (replay protection)
    let drift = if current_tick >= astc.tick {
        current_tick - astc.tick
    } else {
        astc.tick - current_tick
    };
    if drift > cfg.max_tick_drift {
        return AstcResult::TickExpired {
            current: current_tick,
            got: astc.tick,
            max_drift: cfg.max_tick_drift,
        };
    }

    AstcResult::Valid
}
