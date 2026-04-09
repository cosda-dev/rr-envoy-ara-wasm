use core::cmp::Ordering;

/// HRH HookType — maps directly to hbus HookTypeTag
/// GAKES v2 canonical: G→A→X→K→H→E→S→RC→AR
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HookType {
    Ghook,   // governance  — policy/charter gate
    Ahook,   // authority   — ARA/ARM (Rust ONLY)
    Xhook,   // examination — security/anomaly/exploit (immune system)
    Khook,   // knowledge   — Soul context (no abort, transform only)
    Hook,    // execute     — general execution core
    Ehook,   // economy     — pricing/fee/reward
    Shook,   // surface     — AVS/Dart UI (no abort)
    RcHook,  // rule contract — RC frame wrapper
    ArHook,  // actor right   — ARA64 bitmask (Rust ONLY)
}

impl HookType {
    pub const fn execution_order() -> [HookType; 9] {
        [
            HookType::Ghook,
            HookType::Ahook,
            HookType::Xhook,
            HookType::Khook,
            HookType::Hook,
            HookType::Ehook,
            HookType::Shook,
            HookType::RcHook,
            HookType::ArHook,
        ]
    }

    pub fn can_abort(self) -> bool {
        !matches!(self, HookType::Khook | HookType::Shook)
    }

    /// Rust-ONLY hooks — actor must be L0Rr or L1Hace (D10).
    /// Xhook added: immune system = deterministic, no WASM allowed.
    pub fn rust_only(self) -> bool {
        matches!(self, HookType::Ahook | HookType::ArHook | HookType::Xhook)
    }
}

// ── Stage flags (for HookPayload.flags) ─────────────────────────────
pub const FLAG_STAGE_AUTHORITY:  u32 = 1 << 0;
pub const FLAG_STAGE_GOVERNANCE: u32 = 1 << 1;
pub const FLAG_STAGE_EXECUTE:    u32 = 1 << 2;
pub const FLAG_STAGE_STRATEGY:   u32 = 1 << 3;
pub const FLAG_STAGE_EVIDENCE:   u32 = 1 << 4;
pub const FLAG_STAGE_ECONOMY:    u32 = 1 << 5; // new: Ehook stage
pub const FLAG_STAGE_SECURITY:   u32 = 1 << 6; // new: Xhook stage

// ── Hook primitives ─────────────────────────────────────────────────
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct HookId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HookRejection { pub code: u32 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HookViolation  { pub code: u32 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookVerdict {
    Permit,
    Reject(HookRejection),
    Violation(HookViolation),
}

#[derive(Debug)]
pub struct HookPayload<'a> {
    pub soul_context: Option<&'a [u8]>,
    pub flags: u32,
}

impl<'a> HookPayload<'a> {
    pub fn has_soul_context(&self) -> bool { self.soul_context.is_some() }
}

pub type HookEntry = fn(payload: &HookPayload) -> HookVerdict;

#[derive(Clone, Copy)]
pub struct RegisteredHook {
    pub id:            HookId,
    pub priority:      u8,
    pub weight:        u16,
    pub hook_type:     HookType,
    pub entry_point:   HookEntry,
    /// D10: Minimum authority level required (L0=0..L5=5).
    /// actor_level MUST be <= min_authority (lower = more privileged).
    pub min_authority: u8, // 0 = L0Rr (only sovereign), 5 = any actor
}

impl RegisteredHook {
    /// D10/HOLE_D10_02: Canonical default min_authority per HookType.
    /// Convention: lower u8 = more privileged (L0Rr=0 most, L5Viber=5 least).
    pub fn default_min_authority(hook_type: HookType) -> u8 {
        match hook_type {
            HookType::Ahook  => 1, // L0Rr + L1Hace only (Rust-ONLY, sovereign)
            HookType::ArHook => 1, // L0Rr + L1Hace only (ARA64, Rust-ONLY)
            HookType::Xhook  => 1, // L0Rr + L1Hace only (immune = sovereign)
            HookType::Ghook  => 2, // L2Bigtech+ (governance/policy)
            HookType::RcHook => 2, // L2Bigtech+ (rule contract = certified)
            HookType::Hook   => 3, // L3Partner+ (general execute)
            HookType::Ehook  => 3, // L3Partner+ (economy metering)
            HookType::Khook  => 3, // L3Partner+ (knowledge = partner-grade)
            HookType::Shook  => 5, // Any actor (surface = public, L5Viber+)
        }
    }

    /// Auto-set min_authority from hook_type (builder pattern).
    /// Usage: RegisteredHook { ..., min_authority: 0 }.with_default_authority()
    pub fn with_default_authority(mut self) -> Self {
        self.min_authority = Self::default_min_authority(self.hook_type);
        self
    }

    pub fn cmp_queue(a: &Self, b: &Self) -> Ordering {
        // Weight desc, priority asc, hook_id asc — deterministic (T31)
        b.weight.cmp(&a.weight)
            .then_with(|| a.priority.cmp(&b.priority))
            .then_with(|| a.id.cmp(&b.id))
    }
}
