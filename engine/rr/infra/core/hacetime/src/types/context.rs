//! Execution context for CEP runtime.

use alloc::vec::Vec;

use crate::metering::AepSnapshot;

#[derive(Debug, Clone)]
pub struct ExecutionContext {
    pub dim_snapshot: Vec<u8>,
    pub ruleset: Vec<u8>,
    pub asc: [f32; 4],
    pub payload: Vec<u8>,
    pub artifacts: Vec<Vec<u8>>,
    pub fuel_limit: u64,
    pub fuel_used: u64,
    pub deterministic_tick: u64,
}

impl ExecutionContext {
    pub fn new(dim_snapshot: Vec<u8>, ruleset: Vec<u8>, asc: [f32; 4], payload: Vec<u8>) -> Self {
        Self {
            dim_snapshot,
            ruleset,
            asc,
            payload,
            artifacts: Vec::new(),
            fuel_limit: 0,
            fuel_used: 0,
            deterministic_tick: 0,
        }
    }

    #[inline]
    pub fn with_fuel_limit(mut self, fuel_limit: u64) -> Self {
        self.fuel_limit = fuel_limit;
        self
    }

    #[inline]
    pub fn set_fuel_limit(&mut self, fuel_limit: u64) {
        self.fuel_limit = fuel_limit;
    }

    #[inline]
    pub fn set_fuel_used(&mut self, fuel_used: u64) {
        self.fuel_used = core::cmp::min(fuel_used, self.fuel_limit);
    }

    #[inline]
    pub fn remaining_fuel(&self) -> u64 {
        self.fuel_limit.saturating_sub(self.fuel_used)
    }

    #[inline]
    pub fn burn_fuel(&mut self, amount: u64) -> bool {
        let next = self.fuel_used.saturating_add(amount);
        if next > self.fuel_limit {
            return false;
        }
        self.fuel_used = next;
        true
    }

    #[inline]
    pub fn next_tick(&mut self) -> u64 {
        let tick = self.deterministic_tick;
        self.deterministic_tick = self.deterministic_tick.saturating_add(1);
        tick
    }

    #[inline]
    pub fn aep_snapshot(&self) -> AepSnapshot {
        AepSnapshot::from_fuel(self.fuel_limit, self.fuel_used)
    }

    #[inline]
    pub fn push_artifact(&mut self, artifact: Vec<u8>) {
        self.artifacts.push(artifact);
    }
}
