extern crate alloc;

use crate::hrh::types::{HookRejection, HookViolation};
use alloc::vec::Vec;

// ── Hook type taxonomy ──────────────────────────────────────────────
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookTypeTag {
    Ghook,  // governance  — policy/charter gate
    Ahook,  // authority   — ARA/ARM check (Rust ONLY, deterministic)
    Xhook,  // examination — security/anomaly/exploit detection (immune system)
    Khook,  // knowledge   — Soul context, conditional (NO abort, transform only)
    Hook,   // execute     — general execution core
    Ehook,  // economy     — pricing/fee/reward metering (EC layer)
    Shook,  // surface     — AVS/Dart UI (NO abort, bypass auth)
    RcHook, // rule contract — RC frame wrapper
    ArHook, // actor right   — ARA64 bitmask (Rust ONLY)
}

impl HookTypeTag {
    /// GAKES+ canonical execution order
    /// GAKES v2 canonical order: G→A→X→K→H→E→S→RC→AR
    pub const EXECUTION_ORDER: [HookTypeTag; 9] = [
        HookTypeTag::Ghook,
        HookTypeTag::Ahook,
        HookTypeTag::Xhook, // immune system: after authority, before knowledge
        HookTypeTag::Khook,
        HookTypeTag::Hook,
        HookTypeTag::Ehook, // economy: after execute, before surface
        HookTypeTag::Shook,
        HookTypeTag::RcHook,
        HookTypeTag::ArHook,
    ];

    /// Can this hook type abort the chain?
    /// GAKES v2 abort rules:
    ///   NO abort: Khook (transform only), Shook (UI side-effect only)
    ///   MUST abort on violation: Xhook (security breach = chain stop)
    ///   CAN abort: Ghook, Ahook, Hook, Ehook, RcHook, ArHook
    pub fn can_abort(self) -> bool {
        !matches!(self, HookTypeTag::Khook | HookTypeTag::Shook)
    }

    /// Xhook has elevated priority — immune system runs before knowledge
    pub fn is_security_hook(self) -> bool {
        matches!(self, HookTypeTag::Xhook)
    }

    /// Only Rust-native hooks (no WASM) — deterministic authority layer
    pub fn rust_only(self) -> bool {
        matches!(self, HookTypeTag::Ahook | HookTypeTag::ArHook)
    }
}

// ── HookResult ──────────────────────────────────────────────────────
#[derive(Debug)]
pub enum HookResult {
    Continue,
    UpdatePayload(Vec<u8>),
    Abort(HookViolation),
    Rejected(HookRejection),
    Success,
}

// ── HookContext ─────────────────────────────────────────────────────
pub struct HookContext {
    pub payload: Vec<u8>,
    pub soul_context: Option<Vec<u8>>, // Khook conditional
    pub flags: u32,
}

// ── CoreHook trait ──────────────────────────────────────────────────
/// Stateless, Send+Sync. Implemented by:
///   - Rust native hooks
///   - WasmPartnerHook (from infra/hooks/wasm_bridge)
///   - AbiAdapterHook  (from infra/hooks/abi_adapter)
pub trait CoreHook: Send + Sync {
    fn hook_type(&self) -> HookTypeTag;
    fn priority(&self) -> u8 {
        1
    } // 0=CRITICAL,1=STANDARD,2=DEFERRED
    fn weight(&self) -> u16 {
        100
    }

    fn budget(&self) -> HookBudget {
        HookBudget::UNLIMITED
    }

    fn is_authorized(&self, ctx: &HookContext) -> bool;
    fn on_trigger(&self, ctx: &mut HookContext) -> HookResult;
}

// ── HookBus trait ───────────────────────────────────────────────────
/// Execution interface injected into RoydaRuntime as generic param H
pub trait HookBus {
    fn run_pre_authority(&self, ctx: &mut HookContext) -> HookResult;
    fn run_post_authority(&self, ctx: &mut HookContext) -> HookResult;
    fn run_pre_governance(&self, ctx: &mut HookContext) -> HookResult;
    fn run_post_governance(&self, ctx: &mut HookContext) -> HookResult;
    fn run_pre_execution(&self, ctx: &mut HookContext) -> HookResult;
    fn run_post_execution(&self, ctx: &mut HookContext) -> HookResult;
    fn run_pre_commit(&self, ctx: &mut HookContext) -> HookResult;
    fn run_post_commit(&self, ctx: &mut HookContext) -> HookResult;
}

// ── HookExecutionMeta ─────────────────────────────────────────────────
/// Attached to each hook result for deterministic audit trail (T31)
#[derive(Debug, Clone, Copy)]
pub struct HookExecutionMeta {
    pub hook_id: u64,    // stable identifier (FEH-derived in P3)
    pub order: u16,      // position in GAKES+ sequence
    pub stage_flag: u32, // FLAG_STAGE_* from hrh::types
}

// ── HookBudget (T32) ─────────────────────────────────────────────────
/// Resource limits per hook execution.
/// Enforced by HookChain BEFORE calling on_trigger().
#[derive(Debug, Clone, Copy)]
pub struct HookBudget {
    pub max_memory_bytes: u32, // 0 = unlimited (use WasmSandboxPolicy for WASM)
    pub timeout_ms: u32,       // 0 = no timeout (Rust native hooks)
}

impl HookBudget {
    pub const UNLIMITED: Self = Self {
        max_memory_bytes: 0,
        timeout_ms: 0,
    };
    pub const PARTNER_L3: Self = Self {
        max_memory_bytes: 1024 * 1024,
        timeout_ms: 2,
    };
    pub const VIBER_L4: Self = Self {
        max_memory_bytes: 512 * 1024,
        timeout_ms: 1,
    };
}