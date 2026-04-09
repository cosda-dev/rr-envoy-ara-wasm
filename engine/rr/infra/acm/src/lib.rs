//! rr-infra-acm -- ACM governance core (no_std stub)

#![cfg_attr(not(feature = "std_stub"), no_std)]
#![forbid(unsafe_code)]

pub mod core;
pub mod trust;
pub mod acm;
