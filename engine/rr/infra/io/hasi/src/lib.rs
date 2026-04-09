//! # rr-infra-io-hasi
//!
//! HASI — Host-Authority System Interface (IO routing layer)
//! Kernel Dispatcher for Reality Reactor.
//!
//! ## Layer position
//! ```text
//! io/hasi   = pre-dispatch router    (this crate, no_std)
//! refine/hasi = hostcall interface   (traits for WASM, no_std)
//! hacetime  = WASM executor          (consumes refine/hasi, std+wasmtime)
//! ```
//!
//! ## Pipeline (canonical, hasi-runtime-router-spec.v1)
//! ```text
//! RacEnvelope → HasiRouter → [ACE] → [HKCS] → RfnResolver → Dispatcher → ExecResult
//! ```
//!
//! ACE and HKCS currently run phase-1 hardening checks (token/context + capability floor).
//!
//! ## Executor bridge
//! `dispatch::Executor` trait lets hacetime plug in for WASM capsules
//! without pulling std/wasmtime into this no_std crate.
//!
//! ## CAEM
//! - IPO:  Input=RacEnvelope  | Process=route+gate+dispatch | Output=ExecResult
//! - PEG:  Port=RAC.A2A/ABI   | Execute=HasiRouter          | Gate=AceGate/HkcsGate

#![cfg_attr(not(feature = "salvo-bridge"), no_std)]

#[cfg(feature = "salvo-bridge")]
pub mod salvo_bridge;
#[cfg(feature = "salvo-bridge")]
pub mod http_bridge;
pub mod context;
pub mod dispatch;
#[cfg(feature = "salvo-bridge")]
mod io;
pub mod ipo;
pub mod rfn_resolver;
pub mod router;
#[cfg(feature = "salvo-bridge")]
pub use salvo_bridge::{hasi_get, HuriPath};
#[cfg(feature = "salvo-bridge")]
pub use http_bridge::{normalize_huri, read_filtered_artifact, HasiHttpError};
#[cfg(feature = "salvo-bridge")]
pub use io::{filter_realm as hasi_filter_realm, read_artifact as hasi_read_artifact};

// ── Gate modules (phase-1 hardening) ─────────────────────────────────────────
pub mod ace;
pub mod hkcs;

// ── Public surface ────────────────────────────────────────────────────────────
pub use context::{AuthorityScope, DimSnapshot, EvidenceChain, EvidenceEntry, RouterContext};
pub use dispatch::{Dispatcher, ExecResult, Executor, NativeFnExecutor};
pub use ipo::{IpoGate, PassThrough, PipelineError, PipelinePacket};
pub use rfn_resolver::{ExecutionStrategy, RfnResolver, RfnRoute};
pub use router::HasiRouter;

// ── DNA / authority re-exports ────────────────────────────────────────────────
pub use rr_infra_dna::{Aid, AuthorityLevel};
