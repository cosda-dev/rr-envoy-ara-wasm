//! execute_plane.rs — Canon declarations for FEM/APE/ME + NEP (DNA layer).
//!
//! Canon rules:
//! - Hookpoints are owned by execution surfaces (FEM/APE/ME).
//! - NEP is a bound particle and does not define hookpoints.
//! - DNA declares shape only; core runtime enforces behavior.

use crate::authority::AuthorityLevel;

/// Execution surface owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExecuteOwner {
    Fem,
    Ape,
    Me,
}

/// Authority class allowed by a hookpoint slot.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HookAuthorityClass {
    /// Passive observation only.
    A0Passive = 0,
    /// Payload transformation without policy override.
    A1Transform = 1,
    /// Execution influence inside bounded phase.
    A2Influence = 2,
    /// Critical stop/reject capability.
    A3Critical = 3,
}

impl HookAuthorityClass {
    #[inline]
    pub const fn can_reject(self) -> bool {
        matches!(self, Self::A3Critical)
    }
}

/// Canonical FEM hookpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FemHookpoint {
    Entry,
    Gate,
    Exec,
    Post,
    Emit,
}

/// Canonical APE hookpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApeHookpoint {
    Policy,
    Select,
    Orchestrate,
}

/// Canonical ME hookpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MeHookpoint {
    Merge,
    Route,
    Commit,
}

/// Unified hookpoint id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HookpointId {
    Fem(FemHookpoint),
    Ape(ApeHookpoint),
    Me(MeHookpoint),
}

/// Hookpoint declaration. This is canonical metadata, not runtime logic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HookpointSpec {
    pub id: HookpointId,
    pub owner: ExecuteOwner,
    pub priority: u16,
    pub authority_class: HookAuthorityClass,
}

pub const FEM_HOOKPOINTS: [HookpointSpec; 5] = [
    HookpointSpec {
        id: HookpointId::Fem(FemHookpoint::Entry),
        owner: ExecuteOwner::Fem,
        priority: 100,
        authority_class: HookAuthorityClass::A1Transform,
    },
    HookpointSpec {
        id: HookpointId::Fem(FemHookpoint::Gate),
        owner: ExecuteOwner::Fem,
        priority: 200,
        authority_class: HookAuthorityClass::A2Influence,
    },
    HookpointSpec {
        id: HookpointId::Fem(FemHookpoint::Exec),
        owner: ExecuteOwner::Fem,
        priority: 300,
        authority_class: HookAuthorityClass::A2Influence,
    },
    HookpointSpec {
        id: HookpointId::Fem(FemHookpoint::Post),
        owner: ExecuteOwner::Fem,
        priority: 400,
        authority_class: HookAuthorityClass::A2Influence,
    },
    HookpointSpec {
        id: HookpointId::Fem(FemHookpoint::Emit),
        owner: ExecuteOwner::Fem,
        priority: 500,
        authority_class: HookAuthorityClass::A3Critical,
    },
];

pub const APE_HOOKPOINTS: [HookpointSpec; 3] = [
    HookpointSpec {
        id: HookpointId::Ape(ApeHookpoint::Policy),
        owner: ExecuteOwner::Ape,
        priority: 120,
        authority_class: HookAuthorityClass::A3Critical,
    },
    HookpointSpec {
        id: HookpointId::Ape(ApeHookpoint::Select),
        owner: ExecuteOwner::Ape,
        priority: 220,
        authority_class: HookAuthorityClass::A2Influence,
    },
    HookpointSpec {
        id: HookpointId::Ape(ApeHookpoint::Orchestrate),
        owner: ExecuteOwner::Ape,
        priority: 320,
        authority_class: HookAuthorityClass::A2Influence,
    },
];

pub const ME_HOOKPOINTS: [HookpointSpec; 3] = [
    HookpointSpec {
        id: HookpointId::Me(MeHookpoint::Merge),
        owner: ExecuteOwner::Me,
        priority: 140,
        authority_class: HookAuthorityClass::A2Influence,
    },
    HookpointSpec {
        id: HookpointId::Me(MeHookpoint::Route),
        owner: ExecuteOwner::Me,
        priority: 240,
        authority_class: HookAuthorityClass::A2Influence,
    },
    HookpointSpec {
        id: HookpointId::Me(MeHookpoint::Commit),
        owner: ExecuteOwner::Me,
        priority: 340,
        authority_class: HookAuthorityClass::A3Critical,
    },
];

/// Return canonical hookpoint spec for a known id.
pub fn canonical_hookpoint(id: HookpointId) -> Option<HookpointSpec> {
    FEM_HOOKPOINTS
        .iter()
        .chain(APE_HOOKPOINTS.iter())
        .chain(ME_HOOKPOINTS.iter())
        .copied()
        .find(|spec| spec.id == id)
}

/// NEP particle class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NepKind {
    Plg,
    Adt,
    Hok,
    Pak,
    Fix,
}

/// NEP manifest. Note: no hookpoint field by design.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NepManifest {
    pub nep_id: &'static str,
    pub kind: NepKind,
    pub min_authority: AuthorityLevel,
    pub required_class: HookAuthorityClass,
    pub deterministic: bool,
}

/// FEM declaration trait — tooling surface only, no policy intelligence.
pub trait FemSurface {
    fn hookpoints(&self) -> &'static [HookpointSpec] {
        &FEM_HOOKPOINTS
    }
}

/// APE declaration trait — policy/intelligence layer decides NEP selection.
pub trait ApeOrchestrator {
    fn select_nep_ids(
        &self,
        hookpoint: HookpointId,
        authority: AuthorityLevel,
    ) -> &'static [&'static str];
}

/// ME declaration trait — macro merge/routing control over selected particles.
pub trait MeController {
    fn reorder(&self, ids: &mut [&'static str]) {
        ids.sort_unstable();
    }
}
