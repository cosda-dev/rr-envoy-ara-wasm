//! rr-infra-ime
//!
//! IME (Infrastructure Mapping Engine) resolution and planning layer.
//! This crate applies AGME policy to IME intents only.
//!
//! Boundary:
//! - IME resolves and maps execution coordinates.
//! - AGME checks are enforced only inside this IME planner path.
//! - No hook into non-IME runtime components.

#![cfg_attr(feature = "no_std", no_std)]

extern crate alloc;

mod error;
mod hash;
mod planner;
mod registry;

pub use error::ImeError;
pub use planner::{ImeCapability, ImeExecutionIntent, ImePlanner, ImeResolution};
pub use registry::{ImeRegistry, ImeTarget};

pub use rr_infra_dna::{
    canonical_ime_spec, validate_ime_claim, AgmeImeViolation, AuthorityLevel, ImeCode, ImeDomain,
    ImeExecutionClaim, ImeSpec, SealCeiling, AGME_IME_INVARIANTS, IME_CATALOG,
};
