//! Rockbase core (rr) with RocksDB adapter (std).

#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "std")]
extern crate std;

pub mod adapters;
pub mod spi;
