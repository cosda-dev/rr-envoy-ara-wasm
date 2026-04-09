//! SDM cache core (no_std).

#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "std")]
extern crate std;

pub mod policy;
pub mod store;

#[cfg(feature = "std")]
pub mod native;
