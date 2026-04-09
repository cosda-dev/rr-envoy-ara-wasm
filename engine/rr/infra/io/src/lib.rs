#![no_std]

pub mod abi;
pub mod ffi;
pub mod bridge;
pub mod load;
pub mod net_adapter;
pub mod rac;
pub mod storage_adapter;
pub mod wasm_bridge;

pub use abi::{AbiVersion, AbiFrame, AbiType, AbiProfileClass, AbiError, FfiBoundary, ABI_MAGIC};
pub use ffi::FfiCallSite;
pub use bridge::BridgeAdapter;
pub use load::{
    AbiInfo, Afc, CanonicalLoader, EngineDescriptor, EngineKind, EngineLoaderHole, ExecutionCapsule,
    Fac, LoadError, Loader, PartnerEngineKey, RFN_ENGINE_LOADER_HOLE,
};
pub use rac::{
    enforce_rac_call, mode_channel, rac_call_fingerprint, ApiDescriptor, BridgeDescriptor,
    McpDescriptor, NoopRacPolicy, RacCarrier, RacChannel, RacEnvelope, RacEnvelopeHeader, RacError,
    RacMode, RacPolicy, StrictRacPolicy,
};
pub use wasm_bridge::WasmBridge;
