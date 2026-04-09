//! SDM log core (append-only).

#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "std")]
extern crate std;

pub mod entry;
pub mod store;

#[cfg(feature = "std")]
pub mod native;
