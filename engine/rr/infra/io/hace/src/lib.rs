//! HACE_IO: Authority-protected I/O abstraction.
//!
//! No direct syscalls. All operations are mediated by authority gates.

#![no_std]
#![forbid(unsafe_code)]

pub mod buffer;
pub mod evidence;
pub mod event;
pub mod handle;
pub mod policy;
pub mod r#impl;

pub use buffer::{IoBufferId, IoCursor};
pub use evidence::{AlrRef, EvidenceHash};
pub use event::{IoEventId, IoEventKind};
pub use handle::{IoChannel, IoHandle, IoScope};
pub use policy::{IoMode, IoPermission, IoPolicyId};
pub use r#impl::{HaceIoDriver, IoOpError, IoOpEvidence, IoOpResult};
