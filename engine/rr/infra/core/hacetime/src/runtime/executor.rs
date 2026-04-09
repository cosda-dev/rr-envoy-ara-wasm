//! CEP execution entrypoint (wasmtime-backed).

use alloc::vec::Vec;
use wasmtime::{Engine, Linker, Module, Store};

use crate::aepe::{AepeHook, NoopAepeHook};
use crate::cep::validator::validate_cep;
use crate::hasi::register_hasi;
use crate::metering::AepSnapshot;
use crate::runtime::determinism::configure_engine;
use crate::types::context::ExecutionContext;
use crate::types::error::ExecError;
use crate::types::result::{ExecStatus, ExecutionResult};

const DEFAULT_FUEL_LIMIT: u64 = 100_000;

pub struct HacetimeExecutor {
    engine: Engine,
}

impl HacetimeExecutor {
    pub fn new() -> Self {
        Self {
            engine: configure_engine(),
        }
    }

    pub fn run_with_aepe<H: AepeHook>(
        &self,
        wasm: &[u8],
        mut ctx: ExecutionContext,
        fuel_limit: u64,
        aepe_hook: &mut H,
    ) -> Result<ExecutionResult, ExecError> {
        validate_cep(wasm)?;

        let module = Module::new(&self.engine, wasm).map_err(|_| ExecError::InvalidWasm)?;
        let effective_fuel = fuel_limit;
        ctx.set_fuel_limit(effective_fuel);

        aepe_hook.pre_lock(AepSnapshot::from_fuel(effective_fuel, 0));

        let mut store: Store<ExecutionContext> = Store::new(&self.engine, ctx);
        store
            .set_fuel(effective_fuel)
            .map_err(|_| ExecError::Host)?;

        let mut linker = Linker::new(&self.engine);
        register_hasi(&mut linker).map_err(|_| ExecError::Host)?;

        let instance = linker
            .instantiate(&mut store, &module)
            .map_err(|_| ExecError::Trap)?;
        let start = instance
            .get_func(&mut store, "_start")
            .ok_or(ExecError::MissingEntrypoint)?;

        let call_result = start.call(&mut store, &[], &mut []);
        let remaining = store.get_fuel().unwrap_or(0);
        let used = effective_fuel.saturating_sub(remaining);
        store.data_mut().set_fuel_used(used);
        let metering = store.data().aep_snapshot();
        let fuel_depleted = store.data().remaining_fuel() == 0;
        aepe_hook.post_settle(metering);

        match call_result {
            Ok(()) => {
                let ctx = store.data();
                Ok(ExecutionResult {
                    status: ExecStatus::Ok,
                    output: Vec::new(),
                    evidence_hash: hash_evidence(ctx),
                    artifacts: ctx.artifacts.clone(),
                    metering,
                })
            }
            Err(err) => {
                if fuel_depleted || is_out_of_fuel(&err) {
                    return Err(ExecError::OutOfFuel);
                }
                Err(ExecError::Trap)
            }
        }
    }

    pub fn execute(
        &self,
        wasm: &[u8],
        ctx: ExecutionContext,
    ) -> Result<ExecutionResult, ExecError> {
        let fuel_limit = if ctx.fuel_limit == 0 {
            DEFAULT_FUEL_LIMIT
        } else {
            ctx.fuel_limit
        };
        let mut aepe = NoopAepeHook::default();
        self.run_with_aepe(wasm, ctx, fuel_limit, &mut aepe)
    }
}

fn hash_evidence(ctx: &ExecutionContext) -> [u8; 32] {
    use sha3::{Digest, Sha3_256};

    let mut hasher = Sha3_256::new();
    hasher.update(&ctx.dim_snapshot);
    hasher.update(&ctx.payload);
    hasher.finalize().into()
}

pub fn map_exec_error(err: ExecError) -> ExecStatus {
    match err {
        ExecError::OutOfFuel => ExecStatus::Trap,
        _ => ExecStatus::Trap,
    }
}

fn is_out_of_fuel(err: &wasmtime::Error) -> bool {
    let msg = err.to_string();
    msg.contains("fuel") || msg.contains("all fuel consumed") || msg.contains("out of fuel")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_start_wasm() -> &'static [u8] {
        // (module (func (export "_start")))
        &[
            0x00, 0x61, 0x73, 0x6D, // magic
            0x01, 0x00, 0x00, 0x00, // version
            0x01, 0x04, 0x01, 0x60, 0x00, 0x00, // type
            0x03, 0x02, 0x01, 0x00, // func
            0x07, 0x0A, 0x01, 0x06, 0x5F, 0x73, 0x74, 0x61, 0x72, 0x74, 0x00, 0x00, // export
            0x0A, 0x04, 0x01, 0x02, 0x00, 0x0B, // code
        ]
    }

    #[test]
    fn run_with_aepe_reports_fuel_metering() {
        let executor = HacetimeExecutor::new();
        let ctx = ExecutionContext::new(Vec::new(), Vec::new(), [0.0; 4], Vec::new());
        let mut hook = NoopAepeHook::default();
        let result = executor
            .run_with_aepe(minimal_start_wasm(), ctx, 100_000, &mut hook)
            .expect("runtime execute should succeed");

        assert_eq!(result.status, ExecStatus::Ok);
        assert!(result.metering.fuel_used > 0);
        assert!(result.metering.fuel_used <= result.metering.fuel_limit);
        assert!(hook.last_snapshot.is_some());
    }

    #[test]
    fn run_with_aepe_returns_out_of_fuel() {
        let executor = HacetimeExecutor::new();
        let ctx = ExecutionContext::new(Vec::new(), Vec::new(), [0.0; 4], Vec::new());
        let mut hook = NoopAepeHook::default();
        let err = executor
            .run_with_aepe(minimal_start_wasm(), ctx, 0, &mut hook)
            .expect_err("runtime execute should run out of fuel");

        assert_eq!(err, ExecError::OutOfFuel);
    }
}
