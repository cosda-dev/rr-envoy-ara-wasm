//! Deterministic seeded RNG (LCG).

#[derive(Clone, Copy, Debug)]
pub struct LcgRng {
    state: u64,
}

impl LcgRng {
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        // Constants from Numerical Recipes.
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.state
    }
}
