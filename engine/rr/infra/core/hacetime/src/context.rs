//! Execution context used by hacetime.

use crate::metering::EnergyBudget;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PermitToken(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HacetoContext {
    pub permit: PermitToken,
    pub fuel_used: EnergyBudget,
    pub fuel_limit: EnergyBudget,
}

impl HacetoContext {
    pub fn new(permit: PermitToken, fuel_limit: EnergyBudget) -> Self {
        Self {
            permit,
            fuel_used: EnergyBudget(0),
            fuel_limit,
        }
    }

    pub fn consume(&mut self, amount: EnergyBudget) -> bool {
        let next = self.fuel_used.0.saturating_add(amount.0);
        if next > self.fuel_limit.0 {
            return false;
        }
        self.fuel_used = EnergyBudget(next);
        true
    }
}
