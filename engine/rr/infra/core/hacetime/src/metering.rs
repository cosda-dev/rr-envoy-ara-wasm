//! Deterministic metering stubs.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InstructionBudget(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EnergyBudget(pub u64);

pub trait Metering {
    fn charge(&mut self, budget: EnergyBudget, amount: EnergyBudget) -> EnergyBudget;
}

/// Canon mapping for AEP:
/// 1 e = 10_000 fuel units.
pub const FUEL_PER_AEP_UNIT: u64 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AepUnits(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AepSnapshot {
    pub fuel_limit: u64,
    pub fuel_used: u64,
    pub aep_used: AepUnits,
    pub aep_remaining: AepUnits,
}

impl AepSnapshot {
    #[inline]
    pub fn from_fuel(fuel_limit: u64, fuel_used: u64) -> Self {
        let clamped_used = core::cmp::min(fuel_used, fuel_limit);
        let used_e = fuel_to_aep(clamped_used);
        let remaining_e = fuel_to_aep(fuel_limit.saturating_sub(clamped_used));
        Self {
            fuel_limit,
            fuel_used: clamped_used,
            aep_used: used_e,
            aep_remaining: remaining_e,
        }
    }
}

#[inline]
pub fn fuel_to_aep(fuel: u64) -> AepUnits {
    if fuel == 0 {
        return AepUnits(0);
    }
    // ceil(fuel / FUEL_PER_AEP_UNIT)
    AepUnits((fuel.saturating_add(FUEL_PER_AEP_UNIT - 1)) / FUEL_PER_AEP_UNIT)
}

#[cfg(test)]
mod tests {
    use super::{fuel_to_aep, AepUnits};

    #[test]
    fn fuel_to_aep_boundary() {
        assert_eq!(fuel_to_aep(9_999), AepUnits(1));
        assert_eq!(fuel_to_aep(10_000), AepUnits(1));
        assert_eq!(fuel_to_aep(10_001), AepUnits(2));
    }
}
