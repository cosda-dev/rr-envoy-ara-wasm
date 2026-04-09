//! SDM HC (Hyper Composite) core.
//!
//! Purpose: composite storage for fossilized artifacts with DIM snapshots
//! and blockchain-backed receipts.

#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "std")]
extern crate std;

pub mod composite;
pub mod snapshot;

#[cfg(feature = "std")]
pub mod native;
