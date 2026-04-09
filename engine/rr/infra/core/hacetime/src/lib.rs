//! HACETIME: Deterministic Execution Sandbox
//!
//! Authority-bound execution capsule for WASM (no_std surface by default).
//!
//! ## Feature flags
//!
//! | Feature      | Enables                                              |
//! |------------- |------------------------------------------------------|
//! | `std`        | wasmtime runtime, alloc types, CEP loader, ASC       |
//! | `io_dispatch`| `Executor` impl bridge → rr-infra-io-hasi (implies std) |
//!
//! ## Layer position
//!
//! ```text
//! rr-infra-io-hasi  (no_std, io layer)
//!   │ &'static dyn Executor   ← io_dispatch feature wires this
//!   ▼
//! hacetime::io_dispatch       (std, this feature)
//!   │ Mutex<HacetimeEngine>
//!   ▼
//! hacetime core               (no_std surface)
//!   │ uses
//! refine/hasi                 (hostcall trait surface)
//! ```

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

use core::sync::atomic::{AtomicU64, Ordering};

#[cfg(any(feature = "std", feature = "web"))]
extern crate alloc;

extern crate hasi as hasi_ext;

static GLOBAL_TICK: AtomicU64 = AtomicU64::new(1);

/// Deterministic logical tick source for host-side runtime code.
///
/// This must be used instead of wall-clock APIs for metering/reporting paths
/// that need replay-safe behavior.
#[inline]
pub fn tick() -> u64 {
    GLOBAL_TICK.fetch_add(1, Ordering::Relaxed)
}

// ── Core modules (always compiled) ───────────────────────────────────────────
pub mod aepe;
pub mod alr;
pub mod authority;
pub mod capsule;
pub mod context;
pub mod cved;
pub mod engine;
pub mod fuel;
pub mod metering;
pub mod pre_execution;
pub mod rc_model;
pub mod seal;
pub mod step;
pub mod wiring;

// ── std-only modules ──────────────────────────────────────────────────────────
#[cfg(feature = "std")]
pub mod types;

#[cfg(feature = "std")]
pub mod cep;

#[cfg(feature = "std")]
pub mod hasi;

#[cfg(feature = "std")]
pub mod asc;

#[cfg(feature = "std")]
pub mod runtime;

// ── web-only modules ──────────────────────────────────────────────────────────
#[cfg(all(feature = "web", target_arch = "wasm32"))]
pub mod web;

// ── io_dispatch: bridge hacetime → rr-infra-io-hasi Executor trait ───────────
//
// Compiled only when `io_dispatch` feature is active (implies `std`).
// Provides: HacetimeIoDispatch<Pre,Seal,Meter,Fuel> + HacetimeStubDispatch.
//
// Usage:
//   Cargo.toml: hacetime = { ..., features = ["io_dispatch"] }
//   Code:       use hacetime::io_dispatch::HacetimeStubDispatch;
#[cfg(feature = "io_dispatch")]
pub mod io_dispatch;

#[cfg(feature = "hariatime_adapter")]
pub mod hariatime_adapter;
