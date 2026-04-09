//! Energy budget tracking stubs.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EnergyBudget(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EnergySpent(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EnergyDebt(pub u64);

pub trait EnergyLedger {
    fn budget(&self, task: super::task::TaskId) -> EnergyBudget;
    fn spend(&mut self, task: super::task::TaskId, amount: EnergySpent) -> EnergyDebt;
    fn remaining(&self, task: super::task::TaskId) -> EnergyBudget;
}
