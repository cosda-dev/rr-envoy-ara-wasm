//! stubs/ — T18-T23: Hook Actor Stubs for GAKES v2
//! FIX: Temporary IPO pass-through actors — for testing + integration only.
//! ERA5: Replace with real policy/authority/crypto logic in P5.
//!
//! GAKES v2 order: G→A→X→K→H→E→S→RC→AR
//! Each stub follows canonical behavior for its type.
//! NKC Trait Conformance: all stubs impl CoreHook → [NKC] CONFORMED

pub mod ghook_stub;   // T18: governance — policy/charter
pub mod ahook_stub;   // T19: authority  — ARA/ARM
pub mod xhook_stub;   // T20: examination — immune system
pub mod khook_stub;   // T21: knowledge  — soul transform
pub mod hook_stub;    // T22: execute    — general
pub mod ehook_stub;   // T23a: economy   — fee metering
pub mod shook_stub;   // T23b: surface   — UI only

pub use ghook_stub::GhookStub;
pub use ahook_stub::AhookStub;
pub use xhook_stub::XhookStub;
pub use khook_stub::KhookStub;
pub use hook_stub::HookStub;
pub use ehook_stub::EhookStub;
pub use shook_stub::ShookStub;
