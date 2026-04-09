//! ohook.rs — Ohook: Observer Hook (side-channel, NOT in GAKES chain)
//!
//! ARCHITECTURE RULE (CSA sealed):
//!   Ohook does NOT live in HookChain execution order.
//!   It TAPS the chain via ChainTracer / post-execute callback.
//!   Rationale: observers must not affect execution — only record.
//!
//! Usage:
//!   1. Implement OhookHandler
//!   2. Register in OhookBus
//!   3. Call OhookBus::notify_step() from ZeChainTracer or post-execute
//!
//! Ohook rules:
//!   - NEVER mutates payload
//!   - NEVER aborts chain
//!   - NEVER emits APA (only core/evidence may emit)
//!   - read-only access to HookContext + ZeStep
extern crate alloc;

use crate::evidence::trace::ze::ZeStep;
use crate::hbus::traits::HookContext;
use alloc::boxed::Box;
use alloc::vec::Vec;

/// Ohook handler — read-only observer
pub trait OhookHandler: Send + Sync {
    fn label(&self) -> &'static str {
        "ohook"
    }
    fn on_step(&self, step: &ZeStep, ctx: &HookContext);
    fn on_chain_done(&self, final_hash: u32, ctx: &HookContext);
    fn on_chain_abort(&self, code: u32, ctx: &HookContext) {
        let _ = (code, ctx);
    }
}

/// OhookBus — registry of side-channel observers
pub struct OhookBus {
    handlers: Vec<Box<dyn OhookHandler>>,
}

impl OhookBus {
    pub fn new() -> Self {
        Self {
            handlers: Vec::new(),
        }
    }

    pub fn register(&mut self, h: Box<dyn OhookHandler>) {
        self.handlers.push(h);
    }

    /// Called by ZeChainTracer or post-execute wrapper — not by HookChain directly
    pub fn notify_step(&self, step: &ZeStep, ctx: &HookContext) {
        for h in &self.handlers {
            h.on_step(step, ctx);
        }
    }

    pub fn notify_done(&self, final_hash: u32, ctx: &HookContext) {
        for h in &self.handlers {
            h.on_chain_done(final_hash, ctx);
        }
    }

    pub fn notify_abort(&self, code: u32, ctx: &HookContext) {
        for h in &self.handlers {
            h.on_chain_abort(code, ctx);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.handlers.is_empty()
    }
}