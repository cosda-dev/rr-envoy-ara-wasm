//! hbus bridge — re-exports from canonical core/hbus/src/
//! Until hbus becomes its own Cargo crate, we use a path re-export.
//! runtime.rs imports: use crate::hbus::{HookBus, HookContext, HookResult, ...}

// Inline the canonical module directly via path attribute
#[path = "../hbus/src/mod.rs"]
mod hbus_inner;

pub use hbus_inner::*;
