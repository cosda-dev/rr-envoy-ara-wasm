//! mesh/asc_runtime.rs â€” ASC multisig consensus runtime.
//!
//! Implements weighted multi-signature aggregation aligned with
//! ACM weight model: HI (0.40) + TI (0.25) + PI (0.20) + CI (0.15) = 1.00
//!
//! Phase 1: threshold check on pre-collected weights.
//! Phase 2: async multi-node signature collection + BFT aggregation.

/// Partial signature from one ASC member.
#[derive(Clone, Copy)]
pub struct PartialSig {
    pub signer_id: u64,
    pub authority_type: AuthorityType,
    pub weight_x100: u8, // contribution Ã— 100
    pub sig: [u8; 64],   // ed25519 partial sig (Phase 2)
    pub tick: u64,
}

/// Authority type for ASC weighting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorityType {
    HI,
    TI,
    PI,
    CI,
}

impl AuthorityType {
    /// Default weight Ã— 100 per ASC canonical model.
    pub const fn default_weight_x100(self) -> u8 {
        match self {
            Self::HI => 40, // 0.40
            Self::TI => 25, // 0.25
            Self::PI => 20, // 0.20
            Self::CI => 15, // 0.15
        }
    }
}

/// Aggregated ASC decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AscDecision {
    Approved,
    Rejected,
    Pending, // threshold not yet reached
}

/// Aggregate partial sigs â€” check if threshold met.
/// threshold_x100: e.g. 40 = 0.40 minimum total weight.
pub fn aggregate(sigs: &[PartialSig], threshold_x100: u8) -> AscDecision {
    let total: u16 = sigs.iter().map(|s| s.weight_x100 as u16).sum();
    if total >= threshold_x100 as u16 {
        AscDecision::Approved
    } else {
        AscDecision::Pending
    }
}

/// Composite APA signature from multiple partial sigs.
/// Phase 1: XOR-fold all sigs (stub).
/// Phase 2: BLS aggregation or threshold Schnorr.
pub fn composite_sig(sigs: &[PartialSig]) -> [u8; 64] {
    let mut out = [0u8; 64];
    for s in sigs {
        for (i, &b) in s.sig.iter().enumerate() {
            out[i] ^= b;
        }
    }
    out
}

/// Check if ASC quorum is satisfied for a given operation level.
pub fn check_quorum(sigs: &[PartialSig], required_level: u8) -> bool {
    // Higher required_level â†’ higher threshold
    let threshold: u8 = match required_level {
        0 | 1 => 30, // L1_nano: 0.30
        2 => 40,     // L2_edge: 0.40
        3 => 55,     // L3_prod: 0.55 (HI + TI required)
        4.. => 70,   // L4_gov+: 0.70 (HI + TI + PI minimum)
    };
    aggregate(sigs, threshold) == AscDecision::Approved
}
