//! infra/hooks — Transport layer (WASM/ABI bridge)
//!
//! RULE: this crate NEVER executes authority decisions.
//!       It converts external formats → CoreHook → register into hbus.
//!
//! Flow:
//!   AMO (.wasm) → hook_loader (verify FAH+seal)
//!              → wasm_bridge  (sandbox, ABI-gate)
//!              → WasmPartnerHook implements CoreHook
//!              → abi_adapter  (CBOR schema wrap)
//!              → call_contract (RAC/ABI/FFI/E2E runtime contract)
//!              → HookBusImpl.register()  [in core/hbus]
//!
//! Hook types by runtime source (canon cross-runtime-hooks.ail):
//!   go/rust  → Ghook/Ahook/Hook (authority-capable)
//!   py       → Khook/Hook (knowledge + execute)
//!   dart/ts  → Shook (surface, no abort)
//!   php/ts   → RcHook (rule contract)

#![cfg_attr(not(feature = "wasmtime"), no_std)]

pub mod hook_loader;
pub mod wasm_bridge;
pub mod abi_adapter;
pub mod cah;
pub mod call_contract;
pub mod identity;

pub use hook_loader::{AmoDescriptor, LoadError, load_verified};
pub use wasm_bridge::{WasmPartnerHook, WasmSandboxPolicy, WasmLoadError};
pub use abi_adapter::{AbiAdapterHook, AbiSchema};
pub use cah::CahHook;
pub use call_contract::{
    canonicalize_calls, validate_and_prepare, CallContractError, Capability, ConnectMode,
    FanCallContract, FanCallEvent, IsolationLevel, NonceTracker, RuntimeKind,
};
pub use identity::{HookArtifactIdentity, IdentityError};

#[cfg(feature = "registry_sdm")]
pub mod registry;
#[cfg(feature = "registry_sdm")]
pub use registry::{HookManifestEntry, SealStatus, GlobalHookRegistry, RegistryError, REGISTRY_PATH};
