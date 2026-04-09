//! aid.rs — D11: Actor Identity with ActorKind discriminant
//! ActorKind maps to Allia taxonomy (Alliah/Alliag/Alliar/Alliat/Alliav)
//! and drives budget/policy differentiation in GAKES v2.
//!
//! Design: lifetime-based, zero heap, Copy-safe.

// ── ActorKind ────────────────────────────────────────────────────────
/// Actor class discriminant — aligns with Cosda Allia taxonomy.
/// Used by GAKES v2 to apply different budget/policy per entity class.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorKind {
    Alliah = 0, // Human principal (HI)
    Alliag = 1, // AI Agent (AIA — tighter budget, monitored)
    Alliar = 2, // Robot / physical actuator
    Alliat = 3, // Tech infra node (platform service)
    Alliav = 4, // Avatar (virtual presence)
    Alliab = 5, // Business entity (Allio org)
    Alliac = 6, // Cluster (multi-actor composite)
    Allian = 7, // Network participant
    Alliax = 8, // External / Gov / Partner (boundary actors)
}

impl ActorKind {
    /// AI Agents get stricter BudgetCounter limits than humans.
    /// ERA5: per-kind budget tables stored in SDM registry.
    pub fn default_budget_steps(self) -> u32 {
        match self {
            Self::Alliah => 1000, // Human — generous
            Self::Alliag => 200,  // AI Agent — restricted (monitored)
            Self::Alliar => 500,  // Robot — moderate
            Self::Alliat => 800,  // Tech infra — generous
            Self::Alliav => 300,  // Avatar — moderate
            Self::Alliab => 600,  // Business — moderate-generous
            Self::Alliac => 400,  // Cluster — shared budget
            Self::Allian => 300,  // Network — moderate
            Self::Alliax => 100,  // External — most restricted
        }
    }

    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Alliah),
            1 => Some(Self::Alliag),
            2 => Some(Self::Alliar),
            3 => Some(Self::Alliat),
            4 => Some(Self::Alliav),
            5 => Some(Self::Alliab),
            6 => Some(Self::Alliac),
            7 => Some(Self::Allian),
            8 => Some(Self::Alliax),
            _ => None,
        }
    }
}

// ── Aid — Actor Identity ─────────────────────────────────────────────
/// Actor Identity: kind + id string (zero-heap, lifetime-anchored).
/// Replaces old Aid<'a>(&'a str) with structured identity.
#[derive(Debug, Clone, Copy)]
pub struct Aid<'a> {
    pub kind: ActorKind,
    pub id: &'a str, // stable canonical ID (e.g. "ao.anthropic.claude")
}

impl<'a> Aid<'a> {
    pub const fn new(kind: ActorKind, id: &'a str) -> Self {
        Self { kind, id }
    }

    /// Convenience: human actor
    pub const fn human(id: &'a str) -> Self {
        Self {
            kind: ActorKind::Alliah,
            id,
        }
    }

    /// Convenience: AI agent (applies tighter budget)
    pub const fn agent(id: &'a str) -> Self {
        Self {
            kind: ActorKind::Alliag,
            id,
        }
    }

    /// Budget steps for this actor's kind.
    pub fn budget_steps(&self) -> u32 {
        self.kind.default_budget_steps()
    }
}

// Backward compat: old Aid<'a>(&'a str) usage
impl<'a> From<&'a str> for Aid<'a> {
    fn from(id: &'a str) -> Self {
        Self {
            kind: ActorKind::Alliah,
            id,
        } // default to human
    }
}
