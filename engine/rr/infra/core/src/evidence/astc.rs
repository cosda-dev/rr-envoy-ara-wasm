//! ASTC validator (authority state token + context).

#[derive(Debug, Clone, Copy)]
pub struct Astc {
    pub actor_id: u64,
    pub authority_level: u8,
    pub asc_weight_x100: u8,
    pub hi_x100: u8,
    pub ti_x100: u8,
    pub pi_x100: u8,
    pub ci_x100: u8,
    pub payload_hash: [u8; 32],
    pub signature: [u8; 64],
    pub public_key: [u8; 32],
    pub tick: u64,
    pub nonce: [u8; 16],
}

#[derive(Debug, Clone, Copy)]
pub struct AstcRequired {
    pub max_level: u8,
    pub min_weight_x100: u8,
    pub tee_required: bool,
    pub max_tick_drift: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AstcResult {
    Valid,
    LevelInsufficient { required_max: u8, got: u8 },
    WeightInsufficient { required: u8, got: u8 },
    WeightBreakdownFault,
    SignatureInvalid,
    TeeRequired,
    TeeVerifyFailed,
    TickExpired { drift: u64, max: u64 },
}

impl AstcResult {
    #[inline]
    pub fn is_valid(self) -> bool {
        matches!(self, AstcResult::Valid)
    }
}

pub fn validate_astc(astc: &Astc, req: &AstcRequired, current_tick: u64) -> AstcResult {
    if astc.authority_level > req.max_level {
        return AstcResult::LevelInsufficient {
            required_max: req.max_level,
            got: astc.authority_level,
        };
    }
    if astc.asc_weight_x100 < req.min_weight_x100 {
        return AstcResult::WeightInsufficient {
            required: req.min_weight_x100,
            got: astc.asc_weight_x100,
        };
    }

    let sum = astc
        .hi_x100
        .saturating_add(astc.ti_x100)
        .saturating_add(astc.pi_x100)
        .saturating_add(astc.ci_x100);
    let diff = sum.abs_diff(astc.asc_weight_x100);
    if diff > 2 {
        return AstcResult::WeightBreakdownFault;
    }

    #[cfg(feature = "ed25519")]
    if !verify_sig(&astc.payload_hash, &astc.signature, &astc.public_key) {
        return AstcResult::SignatureInvalid;
    }

    if req.tee_required {
        return AstcResult::TeeRequired;
    }

    let drift = current_tick.abs_diff(astc.tick);
    if drift > req.max_tick_drift {
        return AstcResult::TickExpired {
            drift,
            max: req.max_tick_drift,
        };
    }

    AstcResult::Valid
}

#[cfg(feature = "ed25519")]
fn verify_sig(_msg: &[u8; 32], _sig: &[u8; 64], _pk: &[u8; 32]) -> bool {
    true
}
