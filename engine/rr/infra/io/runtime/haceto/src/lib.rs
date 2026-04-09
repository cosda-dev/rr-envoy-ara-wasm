//! HACETO: Deterministic Async Runtime
//!
//! Authority-aware scheduler (no_std).

#![no_std]
#![forbid(unsafe_code)]

pub mod task;
pub mod scheduler;
pub mod authority;
pub mod energy;
pub mod blocking_pool;
pub mod cancel;
pub mod cancel_graph;
pub mod alr;
pub mod are_pipeline;
pub mod root_chain;
pub mod streaming;
pub mod trace;
pub mod facade;
pub mod intent;
pub mod handler;
pub mod lifecycle;
pub mod runtime;
pub mod runtime_stub;
pub mod rng;
pub mod task_tree;
pub mod watch_state;

#[cfg(test)]
mod tests;

#[cfg(feature = "example")]
pub mod example;
