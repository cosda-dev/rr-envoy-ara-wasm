use core::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookType {
    Ghook,
    Ahook,
    Khook,
    Hook,
    Shook,
}

impl HookType {
    pub const fn execution_order() -> [HookType; 5] {
        [
            HookType::Ghook,
            HookType::Ahook,
            HookType::Khook,
            HookType::Hook,
            HookType::Shook,
        ]
    }
}

pub const FLAG_STAGE_AUTHORITY: u32 = 1 << 0;
pub const FLAG_STAGE_GOVERNANCE: u32 = 1 << 1;
pub const FLAG_STAGE_EXECUTE: u32 = 1 << 2;
pub const FLAG_STAGE_STRATEGY: u32 = 1 << 3;
pub const FLAG_STAGE_EVIDENCE: u32 = 1 << 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookStage {
    Authority,
    Governance,
    Execute,
    Strategy,
    Evidence,
    Unknown,
}

impl HookStage {
    pub const fn from_flags(flags: u32) -> Self {
        if flags & FLAG_STAGE_AUTHORITY != 0 {
            HookStage::Authority
        } else if flags & FLAG_STAGE_GOVERNANCE != 0 {
            HookStage::Governance
        } else if flags & FLAG_STAGE_EXECUTE != 0 {
            HookStage::Execute
        } else if flags & FLAG_STAGE_STRATEGY != 0 {
            HookStage::Strategy
        } else if flags & FLAG_STAGE_EVIDENCE != 0 {
            HookStage::Evidence
        } else {
            HookStage::Unknown
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HookIpoInput {
    pub has_soul_context: bool,
    pub flags: u32,
    pub stage: HookStage,
    pub actor_level: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookIpoProcess {
    Process,
    Pass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookIpoOutput {
    Permit,
    Reject,
    Violation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HookIpoFrame {
    pub input: HookIpoInput,
    pub process: HookIpoProcess,
    pub output: HookIpoOutput,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct HookId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HookRejection {
    pub code: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HookViolation {
    pub code: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookVerdict {
    Permit,
    Reject(HookRejection),
    Violation(HookViolation),
}

#[derive(Debug)]
pub struct HookPayload<'a> {
    /// Optional soul context for khook lazy loading.
    pub soul_context: Option<&'a [u8]>,
    /// Deterministic flags (bitset) for routing.
    pub flags: u32,
    /// Actor authority level (L0..L5, lower is more privileged).
    pub actor_level: u8,
}

impl<'a> HookPayload<'a> {
    pub const fn new(flags: u32, soul_context: Option<&'a [u8]>, actor_level: u8) -> Self {
        Self {
            soul_context,
            flags,
            actor_level,
        }
    }

    pub fn has_soul_context(&self) -> bool {
        self.soul_context.is_some()
    }

    pub fn stage(&self) -> HookStage {
        HookStage::from_flags(self.flags)
    }

    pub fn ipo_input(&self) -> HookIpoInput {
        HookIpoInput {
            has_soul_context: self.has_soul_context(),
            flags: self.flags,
            stage: self.stage(),
            actor_level: self.actor_level,
        }
    }
}

pub type HookEntry = fn(payload: &HookPayload) -> HookVerdict;

#[derive(Clone, Copy)]
pub struct RegisteredHook {
    pub id: HookId,
    pub priority: u8,
    pub weight: u16,
    pub entry_point: HookEntry,
}

impl RegisteredHook {
    pub fn cmp_queue(a: &Self, b: &Self) -> Ordering {
        // Weight desc, priority asc, hook_id asc
        b.weight
            .cmp(&a.weight)
            .then_with(|| a.priority.cmp(&b.priority))
            .then_with(|| a.id.cmp(&b.id))
    }
}
