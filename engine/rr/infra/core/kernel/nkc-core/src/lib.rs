#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod aaga;
pub mod event_loop;
pub mod lease;
pub mod types;

pub use aaga::{guard_for_scale, AagaError, AagaGate, NkcCapabilityProfile};
pub use event_loop::{AdmissionRecord, EventLoopStats, NkcEventLoop};
pub use lease::{LeaseError, LeaseGrant, LeaseScope, StaticLeaseStore};
pub use types::{
    AagaState, AuthorizedAction, Bytes, ExecutionGuard, GlobalVerdict, GuardSet, Hash32,
    KernelEvent, LocalVerdict, NkcCapabilities, NkcScale, ReactorBinding, RightClass,
};

#[cfg(test)]
extern crate std;
