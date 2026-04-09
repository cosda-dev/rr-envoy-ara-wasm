//! Hacetime deterministic execution engine.

use crate::capsule::WasmCapsule;
use crate::context::HacetoContext;
use crate::fuel::{FuelEvent, FuelReporter};
use crate::metering::{EnergyBudget, Metering};
use crate::pre_execution::{PreExecutionValidator, SealSignature};
use crate::seal::{MetaVersion, SealVerifier};
use crate::step::{StepFault, StepResult};

pub trait HacetimeExecutor {
    fn execute<'a>(&mut self, capsule: WasmCapsule<'a>, ctx: &mut HacetoContext) -> StepResult;
}

pub struct HacetimeEngine<Pre, Seal, Meter, Fuel> {
    pre: Pre,
    seal: Seal,
    meter: Meter,
    fuel: Fuel,
}

impl<Pre, Seal, Meter, Fuel> HacetimeEngine<Pre, Seal, Meter, Fuel> {
    pub fn new(pre: Pre, seal: Seal, meter: Meter, fuel: Fuel) -> Self {
        Self {
            pre,
            seal,
            meter,
            fuel,
        }
    }
}

impl<Pre, Seal, Meter, Fuel> HacetimeExecutor for HacetimeEngine<Pre, Seal, Meter, Fuel>
where
    Pre: PreExecutionValidator,
    Seal: SealVerifier,
    Meter: Metering,
    Fuel: FuelReporter,
{
    fn execute<'a>(&mut self, capsule: WasmCapsule<'a>, ctx: &mut HacetoContext) -> StepResult {
        if capsule.bytes.is_empty() {
            return StepResult::Failed(StepFault::InvalidModule);
        }

        if !self.pre.verify_module(capsule.module) {
            return StepResult::Failed(StepFault::InvalidModule);
        }
        if module_fingerprint(capsule.bytes) != capsule.module.0 {
            return StepResult::Failed(StepFault::DeterminismViolation);
        }

        if let Some(sig) = capsule.seal {
            if !self.pre.verify_signature(SealSignature(sig.0)) {
                return StepResult::Failed(StepFault::Unauthorized);
            }
            if !self.seal.verify(sig, MetaVersion(capsule.version.0)) {
                return StepResult::Failed(StepFault::InvalidModule);
            }
        }

        let charge = execution_charge(capsule.bytes.len(), capsule.version.0);
        if !ctx.consume(charge) {
            return StepResult::Failed(StepFault::OutOfFuel);
        }

        let remaining_before = EnergyBudget(ctx.fuel_limit.0.saturating_sub(ctx.fuel_used.0));
        let _remaining = self.meter.charge(remaining_before, charge);
        self.fuel.emit_fuel(FuelEvent {
            used: ctx.fuel_used,
            limit: ctx.fuel_limit,
        });

        StepResult::Ready
    }
}

#[inline]
fn execution_charge(module_len: usize, version: u32) -> EnergyBudget {
    let base = (module_len as u64 / 64).saturating_add(1);
    let version_cost = (version as u64) & 0x0f;
    EnergyBudget(base.saturating_add(version_cost))
}

fn module_fingerprint(bytes: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, b) in bytes.iter().enumerate() {
        let lane = i & 31;
        out[lane] = out[lane]
            .wrapping_add(*b)
            .rotate_left(((i as u32) & 0x07) + 1);
        out[(lane + 11) & 31] ^= b.wrapping_add(i as u8);
    }
    out
}
