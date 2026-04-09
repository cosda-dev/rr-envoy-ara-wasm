//! Authority level check — maps level strings to u8 ordinal.

/// Authority error types returned by authority_gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorityError {
    InsufficientLevel { required: &'static str, got: u8 },
    AscWeightFail     { required: f32, got: f32 },
    SignatureInvalid,
    TpmQuoteFail,
}

/// Authority level ordinals (lower = more privileged).
///   L0_root = 0  (kernel/rr internal)
///   L1_nano = 1  (IoT/bare-metal)
///   L2_edge = 2  (edge device)
///   L3_prod = 3  (production system)
///   L4_gov  = 4  (governance)
///   L5_vibe = 5  (vendor/cogen — most restricted)
pub fn level_ordinal(level: &str) -> u8 {
    match level {
        "L0_root" => 0,
        "L1_nano" => 1,
        "L2_edge" => 2,
        "L3_prod" => 3,
        "L4_gov"  => 4,
        "L5_vibe" => 5,
        _         => 5, // unknown → most restricted
    }
}

/// Returns true if `caller_level` is privileged enough for `required`.
/// Lower ordinal = more privileged → caller must be ≤ required ordinal.
pub fn check_level(caller_level: u8, required: &str) -> bool {
    caller_level <= level_ordinal(required)
}
