//! Fuel usage reporting for hacetime execution.

use crate::metering::EnergyBudget;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FuelEvent {
    pub used: EnergyBudget,
    pub limit: EnergyBudget,
}

pub trait FuelReporter {
    fn emit_fuel(&mut self, event: FuelEvent);
}
