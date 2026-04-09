//! io_dispatch.rs — Executor Trait Bridge (hacetime → rr-infra-io-hasi)
//!
//! Feature gate: `io_dispatch` (implies `std`).
//!
//! ## Purpose
//!
//! Bridges `hacetime::HacetimeEngine` into the `rr_infra_io_hasi::Executor`
//! trait so the HASI kernel router can dispatch WASM capsules without knowing
//! about hacetime internals.
//!
//! ## Layer contract
//!
//! ```text
//! rr-infra-io-hasi (no_std, io layer)
//!   │ &'static dyn Executor
//!   ▼
//! HacetimeIoDispatch (std, this module)
//!   │ Mutex<HacetimeEngine<Pre,Seal,Meter,Fuel>>
//!   ▼
//! hacetime core (fuel, metering, step, alr...)
//! ```
//!
//! `io/hasi` crate has ZERO dependency on hacetime — the trait is the only
//! coupling. Replacing hacetime with another executor only requires implementing
//! `Executor` on the new type.
//!
//! ## Wire format (io_dispatch v1)
//!
//! The `raw` bytes passed by the HASI Dispatcher (`packet.raw`) encode a
//! minimal capsule descriptor followed by WASM bytecode:
//!
//! ```text
//! Offset | Size | Field
//! -------|------|---------------------------------------------
//!   0    | 32   | capsule_id:   [u8; 32]
//!  32    | 32   | module_hash:  [u8; 32]
//!  64    |  4   | version:      u32 LE
//!  68    |  8   | fuel_limit:   u64 LE  (0 = use default)
//!  76    |  *   | wasm_bytes:   &[u8]
//!
//! Minimum raw length: 76 bytes.
//! ```
//!
//! ## Usage
//!
//! ```rust,no_run
//! use hacetime::io_dispatch::HacetimeStubDispatch;
//! use rr_infra_io_hasi::dispatch::Dispatcher;
//! use std::sync::LazyLock;
//!
//! static HACETIME: LazyLock<HacetimeStubDispatch> =
//!     LazyLock::new(|| HacetimeStubDispatch::stub("hacetime.wasm", 100_000));
//!
//! let mut dispatcher = Dispatcher::new();
//! dispatcher.register(*b"io", "mod", "wasm", &*HACETIME);
//! ```

use alloc::vec::Vec;
use std::sync::Mutex;

use rr_infra_io_hasi::dispatch::{ExecResult, Executor};

use crate::{
    aepe::{AepeHook, NoopAepeHook},
    capsule::{CapsuleId, CapsuleVersion, WasmCapsule},
    context::{HacetoContext, PermitToken},
    engine::{HacetimeEngine, HacetimeExecutor},
    fuel::{FuelEvent, FuelReporter},
    metering::AepSnapshot,
    metering::{EnergyBudget, Metering},
    pre_execution::{ModuleHash, PreExecutionValidator, SealSignature},
    runtime::executor::HacetimeExecutor as RuntimeExecutor,
    seal::{MetaVersion, SealSig, SealVerifier},
    step::{StepFault, StepResult},
    types::context::ExecutionContext as RuntimeContext,
    types::error::ExecError as RuntimeExecError,
};

// ── Wire format constant ──────────────────────────────────────────────────────

/// Minimum raw payload length for io_dispatch v1 wire format.
pub const IO_DISPATCH_MIN_LEN: usize = 76;

// ── StepFault error code mapping ──────────────────────────────────────────────

const fn fault_code(f: StepFault) -> u8 {
    match f {
        StepFault::InvalidModule => 0xE1,
        StepFault::Unauthorized => 0xE2,
        StepFault::OutOfFuel => 0xE3,
        StepFault::DeterminismViolation => 0xE4,
        StepFault::Trap => 0xE5,
    }
}

/// Map `StepResult` → `ExecResult` for the io_dispatch bridge.
fn step_to_exec(result: StepResult, raw: &[u8], fuel_used: u64, fuel_limit: u64) -> ExecResult {
    match result {
        StepResult::Ready => ExecResult::Ok {
            output_hash: output_hash(raw, fuel_used, fuel_limit),
        },
        StepResult::Pending => ExecResult::Passed,
        StepResult::Failed(fault) => ExecResult::Failed {
            code: fault_code(fault),
        },
    }
}

fn output_hash(raw: &[u8], fuel_used: u64, fuel_limit: u64) -> [u8; 32] {
    let mut hash = [0u8; 32];
    for (idx, byte) in raw.iter().enumerate() {
        let lane = idx & 31;
        hash[lane] = hash[lane]
            .wrapping_add(*byte)
            .rotate_left(((idx as u32) & 0x07) + 1);
        hash[(lane + 17) & 31] ^= byte.wrapping_add(idx as u8);
    }
    for (idx, byte) in fuel_used.to_le_bytes().iter().enumerate() {
        hash[idx] ^= *byte;
    }
    for (idx, byte) in fuel_limit.to_le_bytes().iter().enumerate() {
        hash[idx + 8] ^= *byte;
    }
    hash
}

// ── Concrete no-op stub impls ─────────────────────────────────────────────────
//
// These stubs allow `HacetimeStubDispatch` to be constructed without
// needing real Pre/Seal/Meter/Fuel implementations.
// Replace with production impls when available.

/// PassthroughValidator — accepts every module and signature.
/// Development stub only. Production must verify module hash against registry.
pub struct PassthroughValidator;

impl PreExecutionValidator for PassthroughValidator {
    #[inline(always)]
    fn verify_module(&self, _module: ModuleHash) -> bool {
        true
    }
    #[inline(always)]
    fn verify_signature(&self, _sig: SealSignature) -> bool {
        true
    }
}

/// NoopSealVerifier — skips seal verification.
/// Development stub only. Production must verify against CSA-sealed registry.
pub struct NoopSealVerifier;

impl SealVerifier for NoopSealVerifier {
    #[inline(always)]
    fn verify(&self, _sig: SealSig, _version: MetaVersion) -> bool {
        true
    }
}

/// SimpleMetering — returns remaining budget (limit − used).
pub struct SimpleMetering;

impl Metering for SimpleMetering {
    #[inline(always)]
    fn charge(&mut self, budget: EnergyBudget, amount: EnergyBudget) -> EnergyBudget {
        EnergyBudget(budget.0.saturating_sub(amount.0))
    }
}

/// NoopFuelReporter — discards all fuel events.
/// Replace with ALR-emitting impl when hacetime ALR is wired.
pub struct NoopFuelReporter;

impl FuelReporter for NoopFuelReporter {
    #[inline(always)]
    fn emit_fuel(&mut self, _event: FuelEvent) {}
}

// ── HacetimeIoDispatch ────────────────────────────────────────────────────────

/// Bridges `HacetimeEngine<Pre,Seal,Meter,Fuel>` → `rr_infra_io_hasi::Executor`.
///
/// Uses `std::sync::Mutex` to satisfy `Executor::execute(&self)` while
/// `HacetimeExecutor::execute` needs `&mut self`.
///
/// Construct via `HacetimeStubDispatch::stub()` for development,
/// or `HacetimeIoDispatch::new(engine, label, fuel)` for custom configs.
pub struct HacetimeIoDispatch<Pre, Seal, Meter, Fuel>
where
    Pre: PreExecutionValidator + Send,
    Seal: SealVerifier + Send,
    Meter: Metering + Send,
    Fuel: FuelReporter + Send,
{
    inner: Mutex<HacetimeEngine<Pre, Seal, Meter, Fuel>>,
    runtime: RuntimeExecutor,
    aepe_hook: Mutex<NoopAepeHook>,
    label: &'static str,
    default_fuel: u64,
}

impl<Pre, Seal, Meter, Fuel> HacetimeIoDispatch<Pre, Seal, Meter, Fuel>
where
    Pre: PreExecutionValidator + Send,
    Seal: SealVerifier + Send,
    Meter: Metering + Send,
    Fuel: FuelReporter + Send,
{
    /// Wrap an existing `HacetimeEngine` as an `Executor`.
    pub fn new(
        engine: HacetimeEngine<Pre, Seal, Meter, Fuel>,
        label: &'static str,
        default_fuel: u64,
    ) -> Self {
        Self {
            inner: Mutex::new(engine),
            runtime: RuntimeExecutor::new(),
            aepe_hook: Mutex::new(NoopAepeHook::default()),
            label,
            default_fuel,
        }
    }

    #[cfg(test)]
    fn aepe_passthrough_count(&self) -> u64 {
        match self.aepe_hook.lock() {
            Ok(guard) => guard.passthrough_count,
            Err(poisoned) => poisoned.into_inner().passthrough_count,
        }
    }

    #[cfg(test)]
    fn aepe_last_reason(&self) -> Option<&'static str> {
        match self.aepe_hook.lock() {
            Ok(guard) => guard.last_reason,
            Err(poisoned) => poisoned.into_inner().last_reason,
        }
    }
}

impl<Pre, Seal, Meter, Fuel> Executor for HacetimeIoDispatch<Pre, Seal, Meter, Fuel>
where
    Pre: PreExecutionValidator + Send + Sync,
    Seal: SealVerifier + Send + Sync,
    Meter: Metering + Send + Sync,
    Fuel: FuelReporter + Send + Sync,
{
    /// Deserialise `raw` as io_dispatch v1 wire format, execute WASM capsule.
    ///
    /// Wire format (offsets, LE):
    ///   [0..32]  capsule_id
    ///   [32..64] module_hash
    ///   [64..68] version: u32
    ///   [68..76] fuel_limit: u64  (0 → default_fuel)
    ///   [76..]   wasm_bytes
    fn execute(&self, raw: &[u8]) -> ExecResult {
        // ── Parse header ────────────────────────────────────────────────────
        if raw.len() < IO_DISPATCH_MIN_LEN {
            // Malformed payload — too short for capsule descriptor
            return ExecResult::Failed { code: 0xE0 };
        }

        let id_bytes: [u8; 32] = raw[0..32].try_into().unwrap_or([0u8; 32]);
        let module_bytes: [u8; 32] = raw[32..64].try_into().unwrap_or([0u8; 32]);
        let version = u32::from_le_bytes(raw[64..68].try_into().unwrap_or([0u8; 4]));
        let fuel_hint = u64::from_le_bytes(raw[68..76].try_into().unwrap_or([0u8; 8]));
        let wasm_bytes = &raw[76..];

        // ── Build capsule ────────────────────────────────────────────────────
        let capsule = WasmCapsule {
            id: CapsuleId(id_bytes),
            version: CapsuleVersion(version),
            module: ModuleHash(module_bytes),
            bytes: wasm_bytes,
            seal: None, // TODO: parse optional seal trailer when sealed capsules ship
        };

        // ── Build execution context ──────────────────────────────────────────
        // PermitToken(0): placeholder — RouterContext.permit propagation pending
        // fuel: use hint from payload, fall back to default_fuel
        let fuel = if fuel_hint > 0 {
            fuel_hint
        } else {
            self.default_fuel
        };
        let mut ctx = HacetoContext::new(PermitToken(0), EnergyBudget(fuel));

        // ── Preferred path: real wasmtime runtime + AEP metering ───────────
        if !wasm_bytes.is_empty() {
            let dim = raw[..32].to_vec();
            let runtime_ctx =
                RuntimeContext::new(dim, Vec::new(), [0.0; 4], raw.to_vec()).with_fuel_limit(fuel);

            let runtime_result = match self.aepe_hook.lock() {
                Ok(mut hook) => {
                    self.runtime
                        .run_with_aepe(wasm_bytes, runtime_ctx, fuel, &mut *hook)
                }
                Err(poisoned) => {
                    let mut hook = poisoned.into_inner();
                    self.runtime
                        .run_with_aepe(wasm_bytes, runtime_ctx, fuel, &mut *hook)
                }
            };

            match runtime_result {
                Ok(exec) => {
                    return ExecResult::Ok {
                        output_hash: exec.evidence_hash,
                    };
                }
                Err(RuntimeExecError::OutOfFuel) => {
                    return ExecResult::Failed { code: 0xE3 };
                }
                Err(RuntimeExecError::Trap) => {
                    return ExecResult::Failed { code: 0xE5 };
                }
                Err(err) => {
                    if !should_runtime_passthrough(err) {
                        return ExecResult::Failed {
                            code: map_runtime_error(err),
                        };
                    }
                    record_passthrough(&self.aepe_hook, fuel, passthrough_reason(err));
                }
            }
        } else {
            record_passthrough(&self.aepe_hook, fuel, "aepe_passthrough.empty_wasm");
        }

        // ── Hybrid fallback path: deterministic stub engine ────────────────
        // ── Execute ──────────────────────────────────────────────────────────
        let result = match self.inner.lock() {
            Ok(mut engine) => engine.execute(capsule, &mut ctx),
            Err(poisoned) => {
                // Mutex poisoned (prior panic inside execute) — recover + retry
                poisoned.into_inner().execute(capsule, &mut ctx)
            }
        };

        step_to_exec(result, raw, ctx.fuel_used.0, ctx.fuel_limit.0)
    }

    #[inline(always)]
    fn name(&self) -> &'static str {
        self.label
    }
}

fn should_runtime_passthrough(err: RuntimeExecError) -> bool {
    matches!(
        err,
        RuntimeExecError::MissingEntrypoint | RuntimeExecError::Host
    )
}

fn passthrough_reason(err: RuntimeExecError) -> &'static str {
    match err {
        RuntimeExecError::MissingEntrypoint => "aepe_passthrough.missing_entrypoint",
        RuntimeExecError::Host => "aepe_passthrough.runtime_unavailable",
        _ => "aepe_passthrough.unknown",
    }
}

fn map_runtime_error(err: RuntimeExecError) -> u8 {
    match err {
        RuntimeExecError::OutOfFuel => 0xE3,
        RuntimeExecError::Trap => 0xE5,
        RuntimeExecError::InvalidWasm => 0xE1,
        RuntimeExecError::WasiForbidden => 0xE1,
        RuntimeExecError::MissingEntrypoint => 0xE1,
        RuntimeExecError::Host => 0xE5,
    }
}

fn record_passthrough(aepe_hook: &Mutex<NoopAepeHook>, fuel_limit: u64, reason: &'static str) {
    let snapshot = AepSnapshot::from_fuel(fuel_limit, 0);
    match aepe_hook.lock() {
        Ok(mut hook) => hook.on_passthrough(snapshot, reason),
        Err(poisoned) => poisoned.into_inner().on_passthrough(snapshot, reason),
    }
}

// ── HacetimeStubDispatch — concrete type alias ────────────────────────────────

/// Concrete stub dispatch adapter using all no-op validators.
///
/// Suitable for integration testing and development environments.
/// For production, construct `HacetimeIoDispatch` with real Pre/Seal/Meter/Fuel.
///
/// Example — register as static `Executor` with HASI Dispatcher:
/// ```rust,no_run
/// use hacetime::io_dispatch::HacetimeStubDispatch;
/// use std::sync::LazyLock;
///
/// static WASM_EXEC: LazyLock<HacetimeStubDispatch> =
///     LazyLock::new(|| HacetimeStubDispatch::stub("hacetime.wasm.stub", 100_000));
/// ```
pub type HacetimeStubDispatch =
    HacetimeIoDispatch<PassthroughValidator, NoopSealVerifier, SimpleMetering, NoopFuelReporter>;

impl HacetimeStubDispatch {
    /// Construct a runtime stub adapter (heap allocation).
    pub fn stub(label: &'static str, default_fuel: u64) -> Self {
        Self::new(
            HacetimeEngine::new(
                PassthroughValidator,
                NoopSealVerifier,
                SimpleMetering,
                NoopFuelReporter,
            ),
            label,
            default_fuel,
        )
    }
}

// ── Integration test (cargo test --features io_dispatch) ─────────────────────

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use super::*;
    use rr_infra_io_hasi::dispatch::ExecResult;

    fn minimal_start_wasm() -> &'static [u8] {
        // (module (func (export "_start")))
        &[
            0x00, 0x61, 0x73, 0x6D, // magic
            0x01, 0x00, 0x00, 0x00, // version
            0x01, 0x04, 0x01, 0x60, 0x00, 0x00, // type section
            0x03, 0x02, 0x01, 0x00, // function section
            0x07, 0x0A, 0x01, 0x06, 0x5F, 0x73, 0x74, 0x61, 0x72, 0x74, 0x00, 0x00, // export
            0x0A, 0x04, 0x01, 0x02, 0x00, 0x0B, // code section
        ]
    }

    fn minimal_module_without_start() -> &'static [u8] {
        // (module)
        &[0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00]
    }

    fn raw_with_wasm(fuel_hint: u64) -> Vec<u8> {
        raw_with_wasm_bytes(fuel_hint, minimal_start_wasm())
    }

    fn raw_with_wasm_bytes(fuel_hint: u64, wasm: &[u8]) -> Vec<u8> {
        let mut raw = vec![0u8; 76];
        raw[68..76].copy_from_slice(&fuel_hint.to_le_bytes());
        raw.extend_from_slice(wasm);
        raw
    }

    #[test]
    fn malformed_raw_returns_failed_e0() {
        let exec = HacetimeStubDispatch::stub("test", 1000);
        // Too short — must return Failed { code: 0xE0 }
        let r = exec.execute(&[0u8; 10]);
        assert!(matches!(r, ExecResult::Failed { code: 0xE0 }));
    }

    #[test]
    fn minimal_valid_raw_executes() {
        let exec = HacetimeStubDispatch::stub("test", 1000);
        let raw = raw_with_wasm(0);
        let r = exec.execute(&raw);
        assert!(matches!(r, ExecResult::Ok { .. }));
    }

    #[test]
    fn out_of_fuel_returns_e3() {
        let exec = HacetimeStubDispatch::stub("test", 0);
        let raw = raw_with_wasm(0);
        let r = exec.execute(&raw);
        assert!(matches!(r, ExecResult::Failed { code: 0xE3 }));
    }

    #[test]
    fn fuel_hint_from_payload_overrides_default() {
        let exec = HacetimeStubDispatch::stub("test", 0); // default=0 (would fail)
        let raw = raw_with_wasm(500);
        let r = exec.execute(&raw);
        assert!(matches!(r, ExecResult::Ok { .. }));
    }

    #[test]
    fn executor_name_matches_label() {
        let exec = HacetimeStubDispatch::stub("hacetime.stub", 1000);
        assert_eq!(exec.name(), "hacetime.stub");
    }

    #[test]
    fn empty_wasm_records_aepe_passthrough_audit() {
        let exec = HacetimeStubDispatch::stub("test", 1000);
        let raw = [0u8; 76];
        let _ = exec.execute(&raw);
        assert_eq!(exec.aepe_passthrough_count(), 1);
    }

    #[test]
    fn missing_entrypoint_passthrough_executes_and_audits() {
        let exec = HacetimeStubDispatch::stub("test", 1000);
        let raw = raw_with_wasm_bytes(500, minimal_module_without_start());
        let _ = exec.execute(&raw);
        assert_eq!(exec.aepe_passthrough_count(), 1);
        assert_eq!(
            exec.aepe_last_reason(),
            Some("aepe_passthrough.missing_entrypoint")
        );
    }
}
