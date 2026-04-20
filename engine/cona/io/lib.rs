#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod backpressure;
pub mod binding;
pub mod core;
pub mod egress;
pub mod idempotency;
pub mod ingress;
pub mod loader;
pub mod rac;
pub mod registry;
pub mod resolver;
pub mod router;
pub mod strategy;
pub mod solder;
pub mod trading_strategy;

pub use core::orch::IoOrchestrator;
pub use registry::StrategyRegistry;
