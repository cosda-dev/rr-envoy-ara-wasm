//! wasm_bridge — load WASM AMO → WasmPartnerHook implements CoreHook
//! Transport only: sandboxed, ABI-gated, no authority decisions.
//!
//! CRATE BOUNDARY NOTE:
//!   infra/hooks is a standalone crate. CoreHook/HookContext/HookResult
//!   are re-declared here as local types. When workspace deps are wired
//!   (P3/T19), replace with: use rr_core::hbus::{CoreHook, ...};
//!
//! Runtime matrix (canon cross-runtime-hooks.ail):
//!   go/tinygo → wasm  exports: on_execute() i32
//!   py/pyodide → wasm exports: on_execute() i32
//!   ts/quickjs → wasm exports: on_execute() i32
//!   dart       → wasm exports: on_execute() i32
//!   php        → wasm exports: on_execute() i32
//!
//! Return codes (canonical):
//!    0 = Continue
//!    1 = UpdatePayload
//!   -1 = Abort
//!   -2 = Rejected
extern crate alloc;

use alloc::vec::Vec;

// ── Local type mirrors (replaced by rr_core dep in P3/T19) ─────────
// These MUST stay in sync with core/hbus/src/traits.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookTypeTag {
    Ghook, Ahook, Khook, Hook, Shook, RcHook, ArHook,
}

impl HookTypeTag {
    pub fn can_abort(self) -> bool {
        !matches!(self, HookTypeTag::Khook | HookTypeTag::Shook)
    }
}

pub struct HookContext {
    pub payload:      Vec<u8>,
    pub soul_context: Option<Vec<u8>>,
    pub flags:        u32,
}

#[derive(Debug)]
pub enum HookResult {
    Continue,
    UpdatePayload(Vec<u8>),
    Abort(u32),    // violation code
    Rejected(u32), // rejection code
    Success,
}

pub trait CoreHook: Send + Sync {
    fn hook_type(&self) -> HookTypeTag;
    fn priority(&self)  -> u8  { 1 }
    fn weight(&self)    -> u16 { 100 }
    fn is_authorized(&self, ctx: &HookContext) -> bool;
    fn on_trigger(&self, ctx: &mut HookContext) -> HookResult;
}

// ── Sandbox policy ──────────────────────────────────────────────────
pub struct WasmSandboxPolicy {
    pub memory_pages: u32,
    pub fuel_limit:   u64,
    pub hook_type:    HookTypeTag,
    pub priority:     u8,
    pub weight:       u16,
}

impl WasmSandboxPolicy {
    pub const PARTNER_L3: Self = Self {
        memory_pages: 16, fuel_limit: 100_000,
        hook_type: HookTypeTag::Hook, priority: 1, weight: 100,
    };
    pub const VIBER_L4: Self = Self {
        memory_pages: 8, fuel_limit: 50_000,
        hook_type: HookTypeTag::Shook, priority: 2, weight: 50,
    };
}

// ── Error type ──────────────────────────────────────────────────────
#[derive(Debug)]
pub enum WasmLoadError {
    EmptyModule, CompileFail, LinkFail, InstantiateFail,
}

// ── Feature-gated impl ─────────────────────────────────────────────
#[cfg(feature = "wasmtime")]
mod wasm_live {
    use super::*;
    use wasmtime::{Engine, Module, Store, Linker, Config};

    pub struct WasmPartnerHook {
        wasm_bytes: Vec<u8>,
        policy:     WasmSandboxPolicy,
    }

    impl WasmPartnerHook {
        pub fn new(wasm_bytes: Vec<u8>, policy: WasmSandboxPolicy) -> Result<Self, WasmLoadError> {
            if wasm_bytes.is_empty() { return Err(WasmLoadError::EmptyModule); }
            Ok(Self { wasm_bytes, policy })
        }
    }

    impl CoreHook for WasmPartnerHook {
        fn hook_type(&self) -> HookTypeTag { self.policy.hook_type }
        fn priority(&self)  -> u8          { self.policy.priority }
        fn weight(&self)    -> u16         { self.policy.weight }
        fn is_authorized(&self, _: &HookContext) -> bool { true } // TODO: P3 ASC verify

        fn on_trigger(&self, ctx: &mut HookContext) -> HookResult {
            let mut cfg = Config::new();
            cfg.consume_fuel(true);

            let engine  = match Engine::new(&cfg) { Ok(e) => e, Err(_) => return HookResult::Abort(500) };
            let module  = match Module::new(&engine, &self.wasm_bytes) { Ok(m) => m, Err(_) => return HookResult::Abort(501) };
            let snap    = ctx.payload.clone();
            let mut store: Store<Vec<u8>> = Store::new(&engine, snap);
            let _ = store.set_fuel(self.policy.fuel_limit);

            let mut linker: Linker<Vec<u8>> = Linker::new(&engine);
            let _ = linker.func_wrap("env", "get_payload_len",
                |c: wasmtime::Caller<'_, Vec<u8>>| -> u32 { c.data().len() as u32 });

            // read_payload: WASM reads bytes from host buffer (copy, not reference)
            // ptr/len = WASM linear memory dest; returns bytes_written
            let _ = linker.func_wrap("env", "read_payload_len",
                |c: wasmtime::Caller<'_, Vec<u8>>| -> u32 { c.data().len() as u32 });
            // Note: full read_payload(ptr,len) requires WASM memory export — deferred to T35/P3
            // For now: WASM can query len, read is implicit via return code 1 (UpdatePayload)

            let inst = match linker.instantiate(&mut store, &module) { Ok(i) => i, Err(_) => return HookResult::Abort(502) };
            let f    = match inst.get_typed_func::<(), i32>(&mut store, "on_execute") { Ok(f) => f, Err(_) => return HookResult::Abort(503) };

            match f.call(&mut store, ()) {
                Ok(0)  => HookResult::Continue,
                Ok(1)  => HookResult::UpdatePayload(store.into_data()),
                Ok(-2) => HookResult::Rejected(403),
                _      => HookResult::Abort(504),
            }
        }
    }
    pub use WasmPartnerHook as ActiveWasmHook;
}

#[cfg(not(feature = "wasmtime"))]
mod wasm_stub {
    use super::*;

    pub struct WasmStubHook { pub policy: WasmSandboxPolicy }

    impl WasmStubHook {
        pub fn new(_: Vec<u8>, policy: WasmSandboxPolicy) -> Result<Self, WasmLoadError> {
            Ok(Self { policy })
        }
    }

    impl CoreHook for WasmStubHook {
        fn hook_type(&self) -> HookTypeTag { self.policy.hook_type }
        fn priority(&self)  -> u8          { self.policy.priority }
        fn weight(&self)    -> u16         { self.policy.weight }
        fn is_authorized(&self, _: &HookContext) -> bool { true }
        fn on_trigger(&self, _: &mut HookContext) -> HookResult { HookResult::Continue }
    }
    pub use WasmStubHook as ActiveWasmHook;
}

#[cfg(feature  = "wasmtime")] pub use wasm_live::ActiveWasmHook as WasmPartnerHook;
#[cfg(not(feature = "wasmtime"))] pub use wasm_stub::ActiveWasmHook as WasmPartnerHook;
