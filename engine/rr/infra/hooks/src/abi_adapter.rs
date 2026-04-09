//! abi_adapter — CBOR schema gate wrapping any CoreHook
//! Transport only: validates payload boundary, delegates execution to inner hook.
//! NOTE: Uses local CoreHook mirror until rr_core workspace dep wired (P3/T19).
extern crate alloc;

use alloc::boxed::Box;
use super::wasm_bridge::{CoreHook, HookContext, HookResult, HookTypeTag};

pub struct AbiSchema {
    pub max_bytes: usize,
    pub min_bytes: usize,
    pub schema_id: u16,
}

impl AbiSchema {
    pub const DEFAULT: Self = Self { max_bytes: 4096, min_bytes: 0, schema_id: 0 };
}

pub struct AbiAdapterHook {
    inner:  Box<dyn CoreHook>,
    schema: AbiSchema,
}

impl AbiAdapterHook {
    pub fn new(inner: Box<dyn CoreHook>, schema: AbiSchema) -> Self {
        Self { inner, schema }
    }

    fn validate(&self, payload: &[u8]) -> bool {
        payload.len() <= self.schema.max_bytes && payload.len() >= self.schema.min_bytes
        // TODO: CBOR decode + schema_id check (P3/T18)
    }
}

impl CoreHook for AbiAdapterHook {
    fn hook_type(&self) -> HookTypeTag { self.inner.hook_type() }
    fn priority(&self)  -> u8          { self.inner.priority() }
    fn weight(&self)    -> u16         { self.inner.weight() }
    fn is_authorized(&self, ctx: &HookContext) -> bool { self.inner.is_authorized(ctx) }

    fn on_trigger(&self, ctx: &mut HookContext) -> HookResult {
        if !self.validate(&ctx.payload) {
            return HookResult::Rejected(400);
        }
        let result = self.inner.on_trigger(ctx);
        if let HookResult::UpdatePayload(ref p) = result {
            if !self.validate(p) {
                return HookResult::Rejected(422);
            }
        }
        result
    }
}

// ── T42: ABI Pointer Bridge ───────────────────────────────────────────
// FIX: Temporary IPO pass-through — single static buffer, no memory pool.
// ERA5: Replace with arena allocator or ring buffer in P4 (multi-hook concurrent).
//
// Purpose: Map Rust &[u8] → (WASM offset, len) without full copy.
// Current: Single-slot buffer (one active ABI call at a time).

pub const ABI_BUFFER_MAX: usize = 4096; // Must match AbiSchema::DEFAULT.max_bytes

/// Single-slot ABI buffer — no heap, stack-allocated.
/// STUB: Only supports sequential (non-concurrent) ABI calls.
pub struct AbiPtrBridge {
    buf: [u8; ABI_BUFFER_MAX],
    len: usize,
}

impl AbiPtrBridge {
    pub const fn new() -> Self {
        Self { buf: [0u8; ABI_BUFFER_MAX], len: 0 }
    }

    /// Copy payload into buffer, return (ptr, len) for WASM linker.
    /// Returns None if payload exceeds ABI_BUFFER_MAX.
    pub fn stage(&mut self, payload: &[u8]) -> Option<(*const u8, usize)> {
        if payload.len() > ABI_BUFFER_MAX { return None; }
        self.buf[..payload.len()].copy_from_slice(payload);
        self.len = payload.len();
        // SAFETY: buf is valid for 'self lifetime; WASM call must complete before drop.
        // FIX: In production, wrap in pinned memory or arena.
        Some((self.buf.as_ptr(), self.len))
    }

    /// Read result back after WASM on_execute (if hook signals UpdatePayload).
    pub fn read_result(&self, len: usize) -> &[u8] {
        &self.buf[..len.min(self.len)]
    }

    pub fn clear(&mut self) { self.len = 0; }
}
