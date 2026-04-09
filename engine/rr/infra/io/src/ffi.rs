//! ffi.rs — A02: FfiBoundary re-export + FFI safety contracts
//! FfiBoundary is defined in abi.rs (co-located with AbiFrame).
//! This file provides FFI safety documentation + no_mangle guard pattern.
//!
//! FFI Safety Contract:
//!   1. ALL cross-boundary calls MUST go through FfiBoundary::admit()
//!   2. No direct #[no_mangle] functions without ABI validation
//!   3. Actor authority level MUST be passed in — no implicit escalation
//!
//! FIX: No actual #[no_mangle] exports yet — deferred to P5 when
//!      partner plugin loading is implemented.

pub use crate::abi::FfiBoundary;

/// FFI call site wrapper — ensures ABI frame validation on every extern call.
/// Usage pattern for partner hooks crossing into RR:
///
/// ```ignore
/// // WRONG — bypasses boundary
/// extern "C" fn partner_hook(data: *const u8, len: usize) { ... }
///
/// // CORRECT — goes through FfiBoundary
/// fn partner_hook_safe(frame_bytes: &[u8], actor_level: u8) {
///     match FfiBoundary::admit(frame_bytes, actor_level) {
///         Ok(frame)  => execute(frame),
///         Err(e)     => log_reject(e), // APOPTOSIS on ChecksumMismatch
///     }
/// }
/// ```
pub struct FfiCallSite;

impl FfiCallSite {
    /// Validate + admit. Shorthand for FfiBoundary::admit().
    pub fn validate<'a>(
        raw:         &'a [u8],
        actor_level: u8,
    ) -> Result<crate::abi::AbiFrame<'a>, crate::abi::AbiError> {
        FfiBoundary::admit(raw, actor_level)
    }
}
