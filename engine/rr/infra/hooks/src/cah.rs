//! cah — Classic Adapter Hook (observe only, read-only)
//! Always returns Continue. Never aborts. Shook type.
extern crate alloc;

use super::wasm_bridge::{CoreHook, HookContext, HookResult, HookTypeTag};

pub type CahCallback = fn(ctx: &HookContext, stage: &str);

pub struct CahHook {
    pub label:    &'static str,
    pub callback: CahCallback,
}

impl CahHook {
    pub fn new(label: &'static str, callback: CahCallback) -> Self {
        Self { label, callback }
    }
}

impl CoreHook for CahHook {
    fn hook_type(&self) -> HookTypeTag { HookTypeTag::Shook }
    fn priority(&self)  -> u8          { 2 }  // DEFERRED
    fn weight(&self)    -> u16         { 10 } // lowest weight

    fn is_authorized(&self, _: &HookContext) -> bool { true }

    fn on_trigger(&self, ctx: &mut HookContext) -> HookResult {
        (self.callback)(ctx, self.label);
        HookResult::Continue // CAH NEVER aborts
    }
}