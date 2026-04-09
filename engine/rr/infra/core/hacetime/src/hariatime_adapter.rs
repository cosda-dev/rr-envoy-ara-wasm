//! HariaTime adapter:
//! Haria stream payload -> hacetime authority precheck -> rr-wasm-runtime pool execute.
//!
//! This module intentionally keeps a narrow bridge surface for integration with
//! external stream engines (e.g. comet/haria).

use alloc::vec::Vec;
use std::sync::Arc;

use rr_wasm_runtime::{RuntimeConfig, RuntimeError, WasmRuntime};

use crate::capsule::{CapsuleId, CapsuleVersion, WasmCapsule};
use crate::context::{HacetoContext, PermitToken};
use crate::engine::{HacetimeEngine, HacetimeExecutor};
use crate::fuel::{FuelEvent, FuelReporter};
use crate::metering::{EnergyBudget, Metering};
use crate::pre_execution::{ModuleHash, PreExecutionValidator, SealSignature};
use crate::seal::{MetaVersion, SealSig, SealVerifier};
use crate::step::{StepFault, StepResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdapterError {
    InvalidCapsule,
    Unauthorized,
    OutOfFuel,
    DeterminismViolation,
    RuntimeFailure,
}

#[derive(Debug, Clone)]
pub struct AdapterOutput {
    pub output: Vec<u8>,
    pub module_hash: [u8; 32],
    pub cache_hit: bool,
    pub engine_id: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct AdapterConfig {
    pub fuel_limit: u64,
    pub capsule_version: u32,
    pub permit: u64,
}

impl Default for AdapterConfig {
    fn default() -> Self {
        Self {
            fuel_limit: 100_000,
            capsule_version: 1,
            permit: 0,
        }
    }
}

pub struct HariatimeAdapter {
    runtime: Arc<WasmRuntime>,
    preflight:
        HacetimeEngine<PassthroughValidator, NoopSealVerifier, SimpleMetering, NoopFuelReporter>,
    config: AdapterConfig,
}

impl HariatimeAdapter {
    pub fn new(runtime: Arc<WasmRuntime>, config: AdapterConfig) -> Self {
        Self {
            runtime,
            preflight: HacetimeEngine::new(
                PassthroughValidator,
                NoopSealVerifier,
                SimpleMetering,
                NoopFuelReporter,
            ),
            config,
        }
    }

    pub fn new_default(runtime_config: RuntimeConfig) -> Result<Self, RuntimeError> {
        let runtime = Arc::new(WasmRuntime::new_default(runtime_config)?);
        Ok(Self::new(runtime, AdapterConfig::default()))
    }

    pub fn runtime(&self) -> &Arc<WasmRuntime> {
        &self.runtime
    }

    pub fn execute(&mut self, wasm: &[u8], payload: &[u8]) -> Result<AdapterOutput, AdapterError> {
        if wasm.is_empty() {
            return Err(AdapterError::InvalidCapsule);
        }

        let module_hash = module_fingerprint(wasm);
        let capsule = WasmCapsule {
            id: CapsuleId(module_hash),
            version: CapsuleVersion(self.config.capsule_version),
            module: ModuleHash(module_hash),
            bytes: wasm,
            seal: None::<SealSig>,
        };

        let mut ctx = HacetoContext::new(
            PermitToken(self.config.permit),
            EnergyBudget(self.config.fuel_limit),
        );
        match self.preflight.execute(capsule, &mut ctx) {
            StepResult::Ready | StepResult::Pending => {}
            StepResult::Failed(fault) => return Err(map_fault(fault)),
        }

        let out = self
            .runtime
            .execute(wasm, payload)
            .map_err(|_| AdapterError::RuntimeFailure)?;
        Ok(AdapterOutput {
            output: out.output,
            module_hash: out.module_hash,
            cache_hit: out.cache_hit,
            engine_id: out.engine_id,
        })
    }
}

#[derive(Debug, Clone, Copy)]
struct PassthroughValidator;

impl PreExecutionValidator for PassthroughValidator {
    fn verify_module(&self, _module: ModuleHash) -> bool {
        true
    }

    fn verify_signature(&self, _sig: SealSignature) -> bool {
        true
    }
}

#[derive(Debug, Clone, Copy)]
struct NoopSealVerifier;

impl SealVerifier for NoopSealVerifier {
    fn verify(&self, _sig: SealSig, _version: MetaVersion) -> bool {
        true
    }
}

#[derive(Debug, Clone, Copy)]
struct SimpleMetering;

impl Metering for SimpleMetering {
    fn charge(&mut self, budget: EnergyBudget, amount: EnergyBudget) -> EnergyBudget {
        EnergyBudget(budget.0.saturating_sub(amount.0))
    }
}

#[derive(Debug, Clone, Copy)]
struct NoopFuelReporter;

impl FuelReporter for NoopFuelReporter {
    fn emit_fuel(&mut self, _event: FuelEvent) {}
}

fn map_fault(fault: StepFault) -> AdapterError {
    match fault {
        StepFault::InvalidModule => AdapterError::InvalidCapsule,
        StepFault::Unauthorized => AdapterError::Unauthorized,
        StepFault::OutOfFuel => AdapterError::OutOfFuel,
        StepFault::DeterminismViolation => AdapterError::DeterminismViolation,
        StepFault::Trap => AdapterError::RuntimeFailure,
    }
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

#[cfg(test)]
mod tests {
    use super::{AdapterConfig, HariatimeAdapter};
    use rr_wasm_runtime::RuntimeConfig;

    #[test]
    fn executes_through_runtime_pool() {
        let runtime = rr_wasm_runtime::WasmRuntime::new_default(RuntimeConfig::default())
            .expect("runtime");
        let mut adapter = HariatimeAdapter::new(std::sync::Arc::new(runtime), AdapterConfig::default());

        let out = adapter
            .execute(b"binary-with-run-symbol", b"payload")
            .expect("execute");

        assert_eq!(out.output, b"payload");
    }
}
