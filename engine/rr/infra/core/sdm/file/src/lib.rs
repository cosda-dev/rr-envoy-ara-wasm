//! SDM file backend core traits (no_std).

#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "std")]
extern crate std;

pub mod backend;

#[cfg(feature = "std")]
pub mod native;
