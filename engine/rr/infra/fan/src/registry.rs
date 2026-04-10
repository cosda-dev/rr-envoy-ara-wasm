extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::fmt;

use crate::alias::{alias_matches_runtime, parse_alias_uri, strip_sigil};
use crate::dependency::FanDependency;
use crate::runtime::{ExecutionRoute, RuntimeTarget};
use crate::version::Version;

fn compute_fan_id(name: &str, version: Version) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for b in name.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h ^= version.major as u64;
    h = h.wrapping_mul(1099511628211);
    h ^= version.minor as u64;
    h = h.wrapping_mul(1099511628211);
    h
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FanStatus {
    Draft,
    Active,
    Deprecated,
    Sealed,
}

/// FAN Registry Entry - Canonical FAN definition
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FanEntry<'a> {
    pub alias_uri: &'a str,
    pub fan_id: u64,
    pub fbi_id: &'a str,
    pub name: &'a str,
    pub version: Version,
    pub fap: &'a str,      // Feature Artifact Path (relative)
    pub rrp: &'a str,      // Runtime Resource Path (absolute)
    pub runtime: RuntimeTarget,
    pub route: ExecutionRoute<'a>,
    pub status: FanStatus,
    pub dependencies: Vec<FanDependency<'a>>,
    pub deprecated: bool,
    pub signature: Option<&'a str>, // ZE signature for cloud sync
}

impl<'a> FanEntry<'a> {
    /// Create new FAN entry
    pub fn new(
        name: &'a str,
        version: Version,
        fap: &'a str,
        rrp: &'a str,
    ) -> Self {
        let runtime = RuntimeTarget::Rust;
        Self {
            alias_uri: name,
            fan_id: compute_fan_id(name, version),
            fbi_id: "FBI://unknown",
            name,
            version,
            fap,
            rrp,
            runtime,
            route: ExecutionRoute::local(rrp),
            status: FanStatus::Active,
            dependencies: Vec::new(),
            deprecated: false,
            signature: None,
        }
    }

    pub fn with_alias(mut self, alias_uri: &'a str) -> Self {
        self.alias_uri = alias_uri;
        self
    }

    pub fn with_fbi_id(mut self, fbi_id: &'a str) -> Self {
        self.fbi_id = fbi_id;
        self
    }

    pub fn with_runtime(mut self, runtime: RuntimeTarget) -> Self {
        self.runtime = runtime;
        self
    }

    pub fn with_route(mut self, route: ExecutionRoute<'a>) -> Self {
        self.route = route;
        self
    }

    pub fn with_status(mut self, status: FanStatus) -> Self {
        self.status = status;
        self
    }

    /// Set all dependencies in one shot.
    pub fn with_dependencies(mut self, dependencies: Vec<FanDependency<'a>>) -> Self {
        self.dependencies = dependencies;
        self
    }

    /// Append a single dependency.
    pub fn add_dependency(&mut self, dependency: FanDependency<'a>) {
        self.dependencies.push(dependency);
    }

    /// Mark entry as deprecated
    pub fn deprecate(&mut self) {
        self.deprecated = true;
    }
}

impl<'a> fmt::Display for FanEntry<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@v{}.{}", self.name, self.version.major, self.version.minor)
    }
}

/// FAN Registry - Canonical source of truth for FAN resolution
pub struct FanRegistry<'a> {
    entries: Vec<FanEntry<'a>>,
    alias_index: BTreeMap<&'a str, (&'a str, Version)>,
}

impl<'a> FanRegistry<'a> {
    /// Create new FAN registry
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            alias_index: BTreeMap::new(),
        }
    }

    /// Register FAN entry
    pub fn register(&mut self, entry: FanEntry<'a>) -> Result<(), &'static str> {
        // Check for duplicate entries
        for e in &self.entries {
            if e.name == entry.name && e.version == entry.version {
                return Err("Duplicate FAN entry");
            }
        }

        // Alias must be valid and mapped 1:1 to a FAN version
        let normalized_alias = strip_sigil(entry.alias_uri);
        if let Ok(alias_parts) = parse_alias_uri(normalized_alias) {
            if !alias_matches_runtime(&alias_parts, entry.runtime) {
                return Err("Alias runtime mismatch");
            }
        }

        if let Some((mapped_name, mapped_version)) = self.alias_index.get(normalized_alias) {
            if *mapped_name != entry.name || *mapped_version != entry.version {
                return Err("Alias conflict");
            }
        }

        self.alias_index
            .insert(normalized_alias, (entry.name, entry.version));
        self.entries.push(entry);
        Ok(())
    }

    /// Resolve FAN to RRP with version policy
    pub fn resolve(
        &self,
        name: &str,
        version: Version,
        policy: crate::policy::VersionPolicy,
    ) -> Option<&FanEntry<'a>> {
        // Exact match first
        for e in &self.entries {
            if e.name == name && e.version == version && !e.deprecated {
                return Some(e);
            }
        }

        // Policy-based resolution
        match policy {
            crate::policy::VersionPolicy::Strict => None,
            crate::policy::VersionPolicy::Compatible => {
                // Find compatible version
                for e in &self.entries {
                    if e.name == name && e.version.is_compatible(&version) && !e.deprecated {
                        return Some(e);
                    }
                }
                None
            }
            crate::policy::VersionPolicy::Latest => {
                // Find latest version
                let mut latest: Option<&FanEntry> = None;
                for e in &self.entries {
                    if e.name == name && !e.deprecated {
                        if let Some(current) = latest {
                            if e.version.is_newer_than(&current.version) {
                                latest = Some(e);
                            }
                        } else {
                            latest = Some(e);
                        }
                    }
                }
                latest
            }
        }
    }

    /// Get all entries for a FAN name
    pub fn get_versions(&self, name: &str) -> Vec<&FanEntry<'a>> {
        self.entries
            .iter()
            .filter(|e| e.name == name)
            .collect()
    }

    /// Check if FAN exists
    pub fn exists(&self, name: &str, version: Version) -> bool {
        self.entries
            .iter()
            .any(|e| e.name == name && e.version == version)
    }

    pub fn resolve_alias(
        &self,
        alias_uri: &str,
        policy: crate::policy::VersionPolicy,
    ) -> Option<&FanEntry<'a>> {
        let (name, version) = self.alias_index.get(strip_sigil(alias_uri))?;
        self.resolve(name, *version, policy)
    }

    pub fn alias_exists(&self, alias_uri: &str) -> bool {
        self.alias_index.contains_key(strip_sigil(alias_uri))
    }

    pub fn alias_count(&self) -> usize {
        self.alias_index.len()
    }
}

impl<'a> Default for FanRegistry<'a> {
    fn default() -> Self {
        Self::new()
    }
}
