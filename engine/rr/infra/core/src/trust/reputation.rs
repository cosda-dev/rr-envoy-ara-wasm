use super::types::ActorId;

#[derive(Clone, Debug)]
pub struct Reputation {
    pub actor_id: ActorId,
    pub base_weight: f32,
    pub success_score: f32,
    pub failure_score: f32,
    pub activity_score: f32,
    pub last_update: u64,
    pub decay_factor: f32,
}

impl Reputation {
    pub fn new(actor_id: ActorId, base_weight: f32, now: u64) -> Self {
        Self {
            actor_id,
            base_weight,
            success_score: 1.0,
            failure_score: 1.0,
            activity_score: 1.0,
            last_update: now,
            decay_factor: 0.999,
        }
    }

    pub fn record_success(&mut self, now: u64) {
        self.success_score += 1.0;
        self.last_update = now;
    }

    pub fn record_failure(&mut self, now: u64) {
        self.failure_score += 1.0;
        self.last_update = now;
    }

    pub fn record_activity(&mut self, now: u64) {
        self.activity_score += 0.1;
        self.last_update = now;
    }

    pub fn performance(&self) -> f32 {
        self.success_score / (self.success_score + self.failure_score)
    }

    pub fn decay(&self, now: u64) -> f32 {
        let mut exp = now.saturating_sub(self.last_update);
        let mut base = self.decay_factor;
        let mut acc = 1.0f32;

        // Deterministic exponentiation-by-squaring for integer ticks.
        while exp > 0 {
            if (exp & 1) == 1 {
                acc *= base;
            }
            base *= base;
            exp >>= 1;
        }
        acc
    }
}
