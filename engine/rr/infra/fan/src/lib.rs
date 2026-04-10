//! rr-infra-fan - Canonical FAN Registry for Hace Ecosystem
//!
//! Provides versioned, governed FAN (Feature Artifact Name) resolution
//! with Helio-ready cloud synchronization capabilities.

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

use alloc::string::String;

pub mod version;
pub mod alias;
pub mod dependency;
pub mod runtime;
pub mod validator;
pub mod boot;
pub mod registry;
pub mod resolver;
pub mod policy;
pub mod error;

// Re-export main types for easy access
pub use version::Version;
pub use alias::{alias_matches_runtime, parse_alias_uri, AliasParts};
pub use dependency::{DependencyType, FanDependency};
pub use runtime::{ExecutionMode, ExecutionRoute, RuntimeTarget};
pub use validator::{FanRegistryValidator, ValidationReport};
pub use boot::{BootIndex, BootIndexBuilder};
pub use registry::{FanEntry, FanRegistry, FanStatus};
pub use resolver::{FanResolver, HookFanResolver};
pub use policy::{VersionPolicy, PolicyEngine, DeprecationPolicy};
pub use error::{FanError, FanResult};

/// FAN Registry Builder - For constructing registry with validation
pub struct FanRegistryBuilder<'a> {
    registry: FanRegistry<'a>,
}

impl<'a> FanRegistryBuilder<'a> {
    /// Create new builder
    pub fn new() -> Self {
        Self {
            registry: FanRegistry::new(),
        }
    }

    /// Add FAN entry with validation
    pub fn add_entry(mut self, entry: FanEntry<'a>) -> Result<Self, error::FanError> {
        self.registry.register(entry)
            .map_err(|e| error::FanError::Custom(String::from(e)))?;
        Ok(self)
    }

    /// Build final registry
    pub fn build(self) -> FanRegistry<'a> {
        self.registry
    }
}

impl<'a> Default for FanRegistryBuilder<'a> {
    fn default() -> Self {
        Self::new()
    }
}

/// Integration with Hace ecosystem modules
pub mod integration {
    use super::*;

    /// ACM integration for FAN governance
    pub struct AcmFanGovernance;

    impl AcmFanGovernance {
        /// Validate FAN against ACM policies
        pub fn validate_fan_access(
            _fan: &str,
            _version: Version,
            _actor: &str,
        ) -> Result<(), FanError> {
            // Integration with ACM module for access control
            // This would call ACM's authority validation
            Ok(())
        }
    }

    /// DNA integration for FAN lifecycle management
    pub struct DnaFanLifecycle;

    impl DnaFanLifecycle {
        /// Register FAN in DNA governance scope
        pub fn register_in_dna(
            _fan: &FanEntry,
            _scope: &str,
        ) -> Result<(), FanError> {
            // Integration with DNA module for governance
            Ok(())
        }
    }

    /// Hooks integration for FAN resolution
    pub struct HooksFanResolution;

    impl HooksFanResolution {
        /// Resolve FAN to hook execution context
        pub fn resolve_to_hook_context(
            _fan: &str,
            _version: Version,
        ) -> Result<HookContext, FanError> {
            // Integration with hooks module
            Ok(HookContext::default())
        }
    }

    /// Placeholder for hook context
    #[derive(Default)]
    pub struct HookContext {
        pub fan: String,
        pub version: Version,
        pub hook_type: String,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_compatibility() {
        let v1 = Version::new(1, 0);
        let v2 = Version::new(1, 1);
        let v3 = Version::new(2, 0);

        assert!(v1.is_compatible(&v2));
        assert!(!v1.is_compatible(&v3));
        assert!(v2.is_newer_than(&v1));
    }

    #[test]
    fn test_fan_registry_basic() {
        let mut registry = FanRegistry::new();
        let entry = FanEntry::new(
            "test.fan",
            Version::new(1, 0),
            "/path/to/fap",
            "/absolute/rrp",
        );

        assert!(registry.register(entry).is_ok());
        assert!(registry.exists("test.fan", Version::new(1, 0)));
    }

    #[test]
    fn test_fan_resolution() {
        let mut registry = FanRegistry::new();
        let entry = FanEntry::new(
            "test.fan",
            Version::new(1, 0),
            "/path/to/fap",
            "/absolute/rrp",
        );

        registry.register(entry).unwrap();

        let result = FanResolver::resolve_fan_default(
            &registry,
            "test.fan",
            Version::new(1, 0),
        );

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "/absolute/rrp");
    }

    #[test]
    fn test_strict_dependency_missing_is_rejected() {
        let mut registry = FanRegistry::new();

        let app = FanEntry::new(
            "app.main",
            Version::new(1, 0),
            "/path/app",
            "/rrp/app",
        )
        .with_dependencies(alloc::vec![FanDependency::strict(
            "auth.engine",
            Version::new(1, 0),
        )]);

        registry.register(app).unwrap();

        let result = FanResolver::resolve_fan_default(&registry, "app.main", Version::new(1, 0));
        assert!(matches!(result, Err(FanError::DependencyMissing)));
    }

    #[test]
    fn test_optional_dependency_missing_is_allowed() {
        let mut registry = FanRegistry::new();

        let app = FanEntry::new(
            "app.main",
            Version::new(1, 0),
            "/path/app",
            "/rrp/app",
        )
        .with_dependencies(alloc::vec![FanDependency::optional(
            "vibe.stream",
            Version::new(1, 0),
        )]);

        registry.register(app).unwrap();

        let result = FanResolver::resolve_fan_default(&registry, "app.main", Version::new(1, 0));
        assert!(result.is_ok());
    }

    #[test]
    fn test_version_lock_mismatch_is_rejected() {
        let mut registry = FanRegistry::new();

        let auth = FanEntry::new(
            "auth.engine",
            Version::new(1, 1),
            "/path/auth",
            "/rrp/auth",
        );

        let app = FanEntry::new(
            "app.main",
            Version::new(1, 0),
            "/path/app",
            "/rrp/app",
        )
        .with_dependencies(alloc::vec![FanDependency::strict(
            "auth.engine",
            Version::new(1, 0),
        )
        .with_version_lock(Version::new(1, 0))]);

        registry.register(auth).unwrap();
        registry.register(app).unwrap();

        let result = FanResolver::resolve_fan_default(&registry, "app.main", Version::new(1, 0));
        assert!(matches!(result, Err(FanError::VersionLockMismatch)));
    }

    #[test]
    fn test_dependency_cycle_is_rejected() {
        let mut registry = FanRegistry::new();

        let a = FanEntry::new("a.core", Version::new(1, 0), "/a", "/rrp/a").with_dependencies(
            alloc::vec![FanDependency::strict("b.core", Version::new(1, 0))],
        );
        let b = FanEntry::new("b.core", Version::new(1, 0), "/b", "/rrp/b").with_dependencies(
            alloc::vec![FanDependency::strict("a.core", Version::new(1, 0))],
        );

        registry.register(a).unwrap();
        registry.register(b).unwrap();

        let result = FanResolver::resolve_fan_default(&registry, "a.core", Version::new(1, 0));
        assert!(matches!(result, Err(FanError::DependencyCycle)));
    }

    #[test]
    fn test_alias_resolution_prefers_cloud_in_hybrid() {
        let mut registry = FanRegistry::new();
        let entry = FanEntry::new(
            "vault.exec",
            Version::new(1, 0),
            "/fap/vault",
            "local://vault_exec.so",
        )
        .with_alias("hacex.vault.rust.execute.v1")
        .with_runtime(RuntimeTarget::Rust)
        .with_route(ExecutionRoute::hybrid(
            "local://vault_exec.so",
            "rac://cluster/vault_exec",
        ));

        registry.register(entry).unwrap();

        let local = FanResolver::resolve_alias(
            &registry,
            "hacex.vault.rust.execute.v1",
            VersionPolicy::Strict,
            false,
        )
        .unwrap();
        assert_eq!(local, "local://vault_exec.so");

        let cloud = FanResolver::resolve_alias(
            &registry,
            "hacex.vault.rust.execute.v1",
            VersionPolicy::Strict,
            true,
        )
        .unwrap();
        assert_eq!(cloud, "rac://cluster/vault_exec");
    }

    #[test]
    fn test_alias_conflict_is_rejected() {
        let mut registry = FanRegistry::new();
        let alias = "hacex.auth.python.execute.v1";

        let a = FanEntry::new("auth.v1", Version::new(1, 0), "/fap/auth", "/rrp/auth")
            .with_alias(alias)
            .with_runtime(RuntimeTarget::Python);
        let b = FanEntry::new("auth.v2", Version::new(2, 0), "/fap/auth2", "/rrp/auth2")
            .with_alias(alias)
            .with_runtime(RuntimeTarget::Python);

        registry.register(a).unwrap();
        let result = registry.register(b);
        assert!(result.is_err());
    }

    #[test]
    fn test_alias_runtime_mismatch_is_rejected() {
        let mut registry = FanRegistry::new();
        let entry = FanEntry::new("img.proc", Version::new(1, 0), "/fap/img", "/rrp/img")
            .with_alias("hacex.media.python.proc.v1")
            .with_runtime(RuntimeTarget::Wasm);

        let result = registry.register(entry);
        assert!(result.is_err());
    }

    #[test]
    fn test_boot_index_builder_builds_alias_and_dag_lists() {
        let auth = FanEntry::new("auth.core", Version::new(1, 0), "/fap/auth", "/rrp/auth")
            .with_alias("hacex.auth.rust.core.v1")
            .with_fbi_id("FBI://rust.auth.core.v1")
            .with_runtime(RuntimeTarget::Rust);

        let app = FanEntry::new("app.main", Version::new(1, 0), "/fap/app", "/rrp/app")
            .with_alias("hacex.app.rust.main.v1")
            .with_fbi_id("FBI://rust.app.main.v1")
            .with_runtime(RuntimeTarget::Rust)
            .with_dependencies(alloc::vec![FanDependency::strict(
                "auth.core",
                Version::new(1, 0),
            )]);

        let entries = alloc::vec![auth, app];
        let boot = BootIndexBuilder::build(&entries).unwrap();

        assert_eq!(boot.alias_index.len(), 2);
        assert!(boot.alias_index.contains_key("hacex.auth.rust.core.v1"));
        assert_eq!(boot.dag_prewarm.len(), 1);
        assert_eq!(boot.dag_prewarm[0], "hacex.app.rust.main.v1");
    }

    #[test]
    fn test_typed_shortcut_resolve_end_to_end() {
        let mut rr_registry = FanRegistry::new();
        let entry = FanEntry::new(
            "core.rac",
            Version::new(1, 0),
            "/fap/rac",
            "local://rac_exec.so",
        )
        .with_alias("hacex.core.rust.rac.v1")
        .with_fbi_id("FBI://rust.rac.v1")
        .with_runtime(RuntimeTarget::Rust);
        rr_registry.register(entry).unwrap();

        let mut fem_registry = hace_fem_fan::FanTypeRegistry::new();
        fem_registry
            .register_canonical("@hacex.core.rust.rac.v1")
            .unwrap();
        fem_registry
            .register_latest("rac", "@hacex.core.rust.rac.v1")
            .unwrap();

        let resolved = FanResolver::resolve_typed(
            &rr_registry,
            &fem_registry,
            "rac",
            VersionPolicy::Strict,
            false,
        )
        .unwrap();

        assert_eq!(resolved, "local://rac_exec.so");
    }

    #[test]
    fn test_typed_canonical_alias_resolve_end_to_end() {
        let mut rr_registry = FanRegistry::new();
        let entry = FanEntry::new(
            "knowledge.law",
            Version::new(1, 0),
            "/fap/law",
            "rac://cluster/law_pack",
        )
        .with_alias("hacex.legal.python.know.v1")
        .with_fbi_id("FBI://python.know.v1")
        .with_runtime(RuntimeTarget::Python)
        .with_route(ExecutionRoute::cloud(
            "rac://cluster/law_pack",
            "local://law_fallback",
        ));
        rr_registry.register(entry).unwrap();

        let mut fem_registry = hace_fem_fan::FanTypeRegistry::new();
        fem_registry
            .register_canonical("?hacex.legal.python.know.v1")
            .unwrap();

        let resolved = FanResolver::resolve_typed(
            &rr_registry,
            &fem_registry,
            "?hacex.legal.python.know.v1",
            VersionPolicy::Strict,
            true,
        )
        .unwrap();

        assert_eq!(resolved, "rac://cluster/law_pack");
    }
}
