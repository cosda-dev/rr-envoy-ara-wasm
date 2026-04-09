//! ASC (Actor Security Council) consensus weight check.
//! HI + TI + PI + CI weights tallied by ASC → single f32 [0.0..1.0].

/// Returns true if consensus weight meets threshold.
pub fn check_weight(actual: f32, required: f32) -> bool {
    actual >= required
}

/// Weight contribution per authority type.
/// Partners inject actual values via ExecutionContext.
#[derive(Debug, Clone, Copy, Default)]
pub struct AscWeights {
    pub hi: f32, // Human Intent
    pub ti: f32, // Technical
    pub pi: f32, // Physical
    pub ci: f32, // Civic
}

impl AscWeights {
    /// Compute total consensus weight (sum clamped 0..1).
    pub fn total(&self) -> f32 {
        let raw = self.hi + self.ti + self.pi + self.ci;
        if raw > 1.0 { 1.0 } else if raw < 0.0 { 0.0 } else { raw }
    }
}
