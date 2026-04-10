#![no_std]

//! Deterministic FAN resolver (no_std, fixed-point, proofable).

extern crate alloc;

pub mod call_syntax;
pub mod dag;
pub mod fixed;
pub mod registry;
pub mod resolver;
pub mod score;
pub mod sort;
pub mod trace;
pub mod types;

pub use resolver::{resolve, resolve_checked};
pub use call_syntax::{is_wildcard_pattern, parse_call, CallKind};
pub use dag::{build_lane, choose_mode, DagNode, ExecMode};
pub use registry::{CanonicalFan, FanTypeRegistry, LatestAlias};
pub use sort::{is_sorted_by_pfid, stable_sort_by_pfid};
pub use types::{parse_typed_alias, FanType, Policy, Provider, ResolveError, ResolutionResult, PFID};
