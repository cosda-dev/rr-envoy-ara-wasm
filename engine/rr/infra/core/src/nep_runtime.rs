//! nep_runtime.rs — NEP registry/loader/hot-swap runtime for FEM/APE/ME slots.
//!
//! Canon:
//! - Hookpoints are owned by FEM/APE/ME.
//! - NEP is an injected particle bound to those hookpoints.
//! - Registry maps hookpoint -> ordered NEP ids.

extern crate alloc;

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use rr_infra_dna::{
    canonical_hookpoint, AuthorityLevel, HookAuthorityClass, HookpointId, NepManifest,
};
use spin::RwLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NepOutcome {
    Pass,
    Modify,
    Reject,
}

#[derive(Debug, Clone)]
pub struct NepPacket {
    pub payload: Vec<u8>,
    pub artifacts: Vec<[u8; 32]>,
    pub flags: u32,
    pub actor_id: [u8; 32],
    pub authority: AuthorityLevel,
}

impl NepPacket {
    pub fn new(payload: Vec<u8>, authority: AuthorityLevel) -> Self {
        Self {
            payload,
            artifacts: Vec::new(),
            flags: 0,
            actor_id: [0u8; 32],
            authority,
        }
    }
}

pub trait NepModule: Send + Sync {
    fn manifest(&self) -> NepManifest;
    fn execute(&self, packet: &mut NepPacket) -> NepOutcome;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NepLoadError {
    NotFound,
    Unauthorized,
    InvalidBinary,
}

pub trait NepLoader {
    fn load(&self, nep_id: &str) -> Result<Box<dyn NepModule>, NepLoadError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NepRegistryError {
    HookpointUnknown,
    ModuleNotFound,
    DuplicateBinding,
    BindingAuthorityExceeded,
    CallerAuthorityRejected,
    Loader(NepLoadError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotBinding {
    pub hookpoint: HookpointId,
    pub nep_id: String,
    pub priority: u16,
    pub slot_class: HookAuthorityClass,
}

impl SlotBinding {
    fn cmp_order(a: &Self, b: &Self) -> core::cmp::Ordering {
        a.priority
            .cmp(&b.priority)
            .then_with(|| a.nep_id.cmp(&b.nep_id))
    }
}

#[derive(Default)]
pub struct NepRegistry {
    modules: BTreeMap<String, Box<dyn NepModule>>,
    bindings: Vec<SlotBinding>,
}

impl NepRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_module(&mut self, module: Box<dyn NepModule>) {
        let id = module.manifest().nep_id;
        self.modules.insert(String::from(id), module);
    }

    pub fn load_and_register<L: NepLoader>(
        &mut self,
        loader: &L,
        nep_id: &str,
    ) -> Result<(), NepRegistryError> {
        let module = loader.load(nep_id).map_err(NepRegistryError::Loader)?;
        self.register_module(module);
        Ok(())
    }

    pub fn bind(
        &mut self,
        hookpoint: HookpointId,
        nep_id: &str,
        priority: u16,
        slot_class: HookAuthorityClass,
    ) -> Result<(), NepRegistryError> {
        if canonical_hookpoint(hookpoint).is_none() {
            return Err(NepRegistryError::HookpointUnknown);
        }
        if self
            .bindings
            .iter()
            .any(|it| it.hookpoint == hookpoint && it.nep_id == nep_id)
        {
            return Err(NepRegistryError::DuplicateBinding);
        }
        let module = self
            .modules
            .get(nep_id)
            .ok_or(NepRegistryError::ModuleNotFound)?;
        if module.manifest().required_class > slot_class {
            return Err(NepRegistryError::BindingAuthorityExceeded);
        }
        self.bindings.push(SlotBinding {
            hookpoint,
            nep_id: String::from(nep_id),
            priority,
            slot_class,
        });
        Ok(())
    }

    pub fn execute_hookpoint(
        &self,
        hookpoint: HookpointId,
        packet: &mut NepPacket,
    ) -> Result<NepOutcome, NepRegistryError> {
        let mut ordered: Vec<&SlotBinding> = self
            .bindings
            .iter()
            .filter(|it| it.hookpoint == hookpoint)
            .collect();
        ordered.sort_by(|a, b| SlotBinding::cmp_order(a, b));

        let mut outcome = NepOutcome::Pass;
        for binding in ordered {
            let Some(module) = self.modules.get(&binding.nep_id) else {
                continue;
            };
            let manifest = module.manifest();
            if packet.authority > manifest.min_authority {
                return Err(NepRegistryError::CallerAuthorityRejected);
            }
            if manifest.required_class > binding.slot_class {
                return Err(NepRegistryError::BindingAuthorityExceeded);
            }
            match module.execute(packet) {
                NepOutcome::Pass => {}
                NepOutcome::Modify => outcome = NepOutcome::Modify,
                NepOutcome::Reject => return Ok(NepOutcome::Reject),
            }
        }
        Ok(outcome)
    }

    pub fn hot_swap<L: NepLoader>(
        &mut self,
        loader: &L,
        nep_id: &str,
    ) -> Result<(), NepRegistryError> {
        let module = loader.load(nep_id).map_err(NepRegistryError::Loader)?;
        self.register_module(module);
        Ok(())
    }
}

/// Thread-safe wrapper used by runtime layers.
pub struct NepRuntime {
    inner: RwLock<NepRegistry>,
}

impl NepRuntime {
    pub fn new() -> Self {
        Self {
            inner: RwLock::new(NepRegistry::new()),
        }
    }

    pub fn register_module(&self, module: Box<dyn NepModule>) {
        self.inner.write().register_module(module);
    }

    pub fn bind(
        &self,
        hookpoint: HookpointId,
        nep_id: &str,
        priority: u16,
        slot_class: HookAuthorityClass,
    ) -> Result<(), NepRegistryError> {
        self.inner
            .write()
            .bind(hookpoint, nep_id, priority, slot_class)
    }

    pub fn load_and_register<L: NepLoader>(
        &self,
        loader: &L,
        nep_id: &str,
    ) -> Result<(), NepRegistryError> {
        self.inner.write().load_and_register(loader, nep_id)
    }

    pub fn execute(
        &self,
        hookpoint: HookpointId,
        packet: &mut NepPacket,
    ) -> Result<NepOutcome, NepRegistryError> {
        self.inner.read().execute_hookpoint(hookpoint, packet)
    }

    pub fn hot_swap<L: NepLoader>(&self, loader: &L, nep_id: &str) -> Result<(), NepRegistryError> {
        self.inner.write().hot_swap(loader, nep_id)
    }
}

impl Default for NepRuntime {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::boxed::Box;

    use rr_infra_dna::{FemHookpoint, HookpointId, NepKind};

    use super::*;

    struct AddOne {
        manifest: NepManifest,
    }

    impl AddOne {
        fn new(id: &'static str) -> Self {
            Self {
                manifest: NepManifest {
                    nep_id: id,
                    kind: NepKind::Adt,
                    min_authority: AuthorityLevel::L4Ext,
                    required_class: HookAuthorityClass::A1Transform,
                    deterministic: true,
                },
            }
        }
    }

    impl NepModule for AddOne {
        fn manifest(&self) -> NepManifest {
            self.manifest
        }

        fn execute(&self, packet: &mut NepPacket) -> NepOutcome {
            packet.payload.push(1);
            NepOutcome::Modify
        }
    }

    struct Rejecting {
        manifest: NepManifest,
    }

    impl Rejecting {
        fn new(id: &'static str) -> Self {
            Self {
                manifest: NepManifest {
                    nep_id: id,
                    kind: NepKind::Hok,
                    min_authority: AuthorityLevel::L4Ext,
                    required_class: HookAuthorityClass::A3Critical,
                    deterministic: true,
                },
            }
        }
    }

    impl NepModule for Rejecting {
        fn manifest(&self) -> NepManifest {
            self.manifest
        }

        fn execute(&self, _packet: &mut NepPacket) -> NepOutcome {
            NepOutcome::Reject
        }
    }

    struct StaticLoader;

    impl NepLoader for StaticLoader {
        fn load(&self, nep_id: &str) -> Result<Box<dyn NepModule>, NepLoadError> {
            match nep_id {
                "adt.add.v1" => Ok(Box::new(AddOne::new("adt.add.v1"))),
                "hok.reject.v1" => Ok(Box::new(Rejecting::new("hok.reject.v1"))),
                _ => Err(NepLoadError::NotFound),
            }
        }
    }

    #[test]
    fn registry_executes_in_priority_then_id_order() {
        let rt = NepRuntime::new();
        let loader = StaticLoader;
        rt.load_and_register(&loader, "adt.add.v1").unwrap();

        rt.bind(
            HookpointId::Fem(FemHookpoint::Exec),
            "adt.add.v1",
            300,
            HookAuthorityClass::A1Transform,
        )
        .unwrap();

        let mut packet = NepPacket::new(alloc::vec![9], AuthorityLevel::L4Ext);
        let out = rt
            .execute(HookpointId::Fem(FemHookpoint::Exec), &mut packet)
            .unwrap();
        assert_eq!(out, NepOutcome::Modify);
        assert_eq!(packet.payload, alloc::vec![9, 1]);
    }

    #[test]
    fn hot_swap_replaces_behavior_without_rebind() {
        let rt = NepRuntime::new();
        let loader = StaticLoader;
        rt.load_and_register(&loader, "adt.add.v1").unwrap();
        rt.bind(
            HookpointId::Fem(FemHookpoint::Post),
            "adt.add.v1",
            400,
            HookAuthorityClass::A1Transform,
        )
        .unwrap();

        let mut packet = NepPacket::new(alloc::vec![2], AuthorityLevel::L4Ext);
        let out = rt
            .execute(HookpointId::Fem(FemHookpoint::Post), &mut packet)
            .unwrap();
        assert_eq!(out, NepOutcome::Modify);
        assert_eq!(packet.payload, alloc::vec![2, 1]);

        rt.hot_swap(&loader, "hok.reject.v1").unwrap();
        // rebind rejector into same hookpoint
        rt.bind(
            HookpointId::Fem(FemHookpoint::Post),
            "hok.reject.v1",
            410,
            HookAuthorityClass::A3Critical,
        )
        .unwrap();

        let mut packet2 = NepPacket::new(alloc::vec![2], AuthorityLevel::L4Ext);
        let out2 = rt
            .execute(HookpointId::Fem(FemHookpoint::Post), &mut packet2)
            .unwrap();
        assert_eq!(out2, NepOutcome::Reject);
    }
}
