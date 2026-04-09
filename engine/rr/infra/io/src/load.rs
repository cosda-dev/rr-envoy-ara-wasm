
use crate::abi::AbiVersion;
use crate::rac::{RacMode, RacPolicy};

/// Descriptor produced by resolver layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngineDescriptor {
    pub id: &'static str,
    pub fap: &'static str,
    pub kind: EngineKind,
    pub abi: AbiVersion,
    pub rac: RacMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineKind {
    Core,
    Mod,
    X,
}

/// ABI info extracted from artifact metadata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AbiInfo {
    pub version: AbiVersion,
    pub vendor: &'static str,
}

/// Execution capsule returned by loader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExecutionCapsule {
    pub engine_id: &'static str,
    pub fap: &'static str,
    pub abi: AbiVersion,
    pub sealed: bool,
    pub rac: RacMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadError {
    AbiMismatch,
    CoreOverrideForbidden,
    InvalidDescriptor,
}

pub const RFN_ENGINE_LOADER_HOLE: &str = "k.infra.hole.engine_loader";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Afc<'a> {
    pub code: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fac<'a> {
    pub code: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartnerEngineKey<'a> {
    pub partner: &'a str,
    pub domain: &'a str,
    pub engine: &'a str,
}

pub trait EngineLoaderHole {
    fn resolve_partner_rrp(
        &self,
        key: PartnerEngineKey<'_>,
        afc: Afc<'_>,
        fac: Fac<'_>,
    ) -> Option<&'static str>;

    fn load_partner_cep(
        &self,
        desc: EngineDescriptor,
        abi: AbiInfo,
        key: PartnerEngineKey<'_>,
        afc: Afc<'_>,
        fac: Fac<'_>,
    ) -> Result<ExecutionCapsule, LoadError>;
}

/// Loader contract (Phase 1 skeleton)
pub trait Loader {
    fn load(&self, desc: EngineDescriptor, abi: AbiInfo) -> Result<ExecutionCapsule, LoadError>;
}

/// Default loader with strict ABI checks (canonical rule).
pub struct CanonicalLoader;

impl CanonicalLoader {
    pub fn check_abi(desc: EngineDescriptor, abi: AbiInfo) -> Result<(), LoadError> {
        if desc.abi != abi.version {
            return Err(LoadError::AbiMismatch);
        }
        Ok(())
    }

    pub fn build_capsule(desc: EngineDescriptor) -> Result<ExecutionCapsule, LoadError> {
        if desc.id.is_empty() || desc.fap.is_empty() {
            return Err(LoadError::InvalidDescriptor);
        }

        let sealed = matches!(desc.kind, EngineKind::Core);
        Ok(ExecutionCapsule {
            engine_id: desc.id,
            fap: desc.fap,
            abi: desc.abi,
            sealed,
            rac: desc.rac,
        })
    }
}

impl Loader for CanonicalLoader {
    fn load(&self, desc: EngineDescriptor, abi: AbiInfo) -> Result<ExecutionCapsule, LoadError> {
        Self::check_abi(desc, abi)?;
        Self::build_capsule(desc)
    }
}

impl CanonicalLoader {
    /// Phase 1 hook: RAC-gated load (ABI + policy).
    pub fn load_with_rac(
        &self,
        desc: EngineDescriptor,
        abi: AbiInfo,
        rac: &dyn RacPolicy,
    ) -> Result<ExecutionCapsule, LoadError> {
        if !rac.allow_abi(&desc, &abi) {
            return Err(LoadError::AbiMismatch);
        }
        Self::check_abi(desc, abi)?;
        Self::build_capsule(desc)
    }
}