//! rr_runtime — Royal Runtime: execution engines + enforcement.
//!
//! Sprint 0: signature, evidence (ring buffer), memory (bump+slab)
//! Sprint 1: astc_validator, dim_builder, rc_executor, apa_emitter,
//!           kernel_executor (full pipeline)
//!
//! DNA = seed (rr-infra-dna).  This crate = execution.  Never conflate.

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

// ── Sprint 0 ─────────────────────────────────────────────────────────────────
pub mod authority;
pub mod asc;
pub mod signature;
pub mod evidence;
pub mod memory;
pub mod hash;

// ── Sprint 1 ─────────────────────────────────────────────────────────────────
pub mod astc_validator;
pub mod dim_builder;
pub mod rc_executor;
pub mod apa_emitter;
pub mod kernel_executor;   // THE execution path — CKA calls this

// ── Stubs (state, ape, rac, rcm, economy, ledger, tpm) ───────────────────────
mod stubs;
pub use stubs::{state, ape, rac, rcm, economy, ledger, tpm};

// ── Convenience re-exports ────────────────────────────────────────────────────
pub use kernel_executor::{kernel_execute, KernelError, KernelOutput, Astc};
pub use apa_emitter::{ApaBundle, PlAnchor};
pub use dim_builder::{DimSnapshot, Ruleset};
pub use astc_validator::AstcResult;
