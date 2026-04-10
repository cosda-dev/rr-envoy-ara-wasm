use alloc::string::String;
use alloc::vec::Vec;

use crate::alias::{parse_alias_uri, strip_sigil};
use crate::dependency::DependencyType;
use crate::error::FanError;
use crate::policy::VersionPolicy;
use crate::registry::{FanEntry, FanRegistry};
use crate::version::Version;
use hace_fem_fan::FanTypeRegistry;

/// FAN Resolution Engine - Canonical FAN -> RRP mapping
pub struct FanResolver;

impl FanResolver {
    /// Resolve FAN to RRP with policy enforcement.
    pub fn resolve_fan<'a>(
        registry: &'a FanRegistry<'a>,
        fan: &str,
        version: Version,
        policy: VersionPolicy,
    ) -> Result<&'a str, FanError> {
        let entry = registry
            .resolve(fan, version, policy)
            .ok_or(FanError::NotFound)?;

        if entry.deprecated {
            return Err(FanError::Deprecated);
        }

        Self::validate_dependencies_for_entry(registry, entry, policy, &mut Vec::new())?;
        Ok(entry.rrp)
    }

    /// Resolve FAN with default policy (Compatible).
    pub fn resolve_fan_default<'a>(
        registry: &'a FanRegistry<'a>,
        fan: &str,
        version: Version,
    ) -> Result<&'a str, FanError> {
        Self::resolve_fan(registry, fan, version, VersionPolicy::Compatible)
    }

    /// Resolve by alias URI and choose local/cloud route.
    pub fn resolve_alias<'a>(
        registry: &'a FanRegistry<'a>,
        alias_uri: &str,
        policy: VersionPolicy,
        prefer_cloud: bool,
    ) -> Result<&'a str, FanError> {
        parse_alias_uri(alias_uri)?;

        let entry = registry
            .resolve_alias(alias_uri, policy)
            .ok_or(FanError::AliasNotFound)?;

        if entry.deprecated {
            return Err(FanError::Deprecated);
        }

        Self::validate_dependencies_for_entry(registry, entry, policy, &mut Vec::new())?;
        entry.route.select(prefer_cloud)
    }

    /// Resolve from FEM typed registry end-to-end:
    /// shortcut/canonical typed alias -> infra alias -> execution route.
    pub fn resolve_typed<'a>(
        registry: &'a FanRegistry<'a>,
        fem_registry: &FanTypeRegistry<'_>,
        alias_or_short: &str,
        policy: VersionPolicy,
        prefer_cloud: bool,
    ) -> Result<&'a str, FanError> {
        let canonical = if alias_or_short
            .as_bytes()
            .first()
            .map(|c| matches!(c, b'@' | b'?' | b'&' | b'$' | b'#' | b'~'))
            .unwrap_or(false)
            || alias_or_short.contains('.')
        {
            fem_registry.resolve_canonical(alias_or_short)?
        } else {
            fem_registry.resolve_shortcut(alias_or_short)?
        };

        Self::resolve_alias(registry, strip_sigil(canonical.alias), policy, prefer_cloud)
    }

    /// Batch resolve multiple FANs.
    pub fn resolve_multiple<'a>(
        registry: &'a FanRegistry<'a>,
        fans: &[(&str, Version)],
        policy: VersionPolicy,
    ) -> Vec<Result<&'a str, FanError>> {
        fans.iter()
            .map(|(fan, version)| Self::resolve_fan(registry, fan, *version, policy))
            .collect()
    }

    /// Validate FAN resolution chain.
    pub fn validate_chain<'a>(
        registry: &'a FanRegistry<'a>,
        chain: &[(&str, Version)],
        policy: VersionPolicy,
    ) -> Result<Vec<&'a str>, FanError> {
        let mut resolved = Vec::new();
        for (fan, version) in chain {
            let rrp = Self::resolve_fan(registry, fan, *version, policy)?;
            resolved.push(rrp);
        }
        Ok(resolved)
    }

    fn validate_dependencies_for_entry<'a>(
        registry: &'a FanRegistry<'a>,
        entry: &'a FanEntry<'a>,
        policy: VersionPolicy,
        visited: &mut Vec<(&'a str, Version)>,
    ) -> Result<(), FanError> {
        if visited
            .iter()
            .any(|(name, version)| *name == entry.name && *version == entry.version)
        {
            return Err(FanError::DependencyCycle);
        }

        visited.push((entry.name, entry.version));

        for dep in &entry.dependencies {
            let resolved = registry.resolve(dep.fan, dep.version, policy);

            match dep.dep_type {
                DependencyType::Strict => {
                    let dep_entry = resolved.ok_or(FanError::DependencyMissing)?;
                    if let Some(lock) = dep.version_lock {
                        if dep_entry.version != lock {
                            return Err(FanError::VersionLockMismatch);
                        }
                    }
                    Self::validate_dependencies_for_entry(registry, dep_entry, policy, visited)?;
                }
                DependencyType::Optional => {
                    if let Some(dep_entry) = resolved {
                        if let Some(lock) = dep.version_lock {
                            if dep_entry.version != lock {
                                return Err(FanError::VersionLockMismatch);
                            }
                        }
                        Self::validate_dependencies_for_entry(registry, dep_entry, policy, visited)?;
                    }
                }
            }
        }

        visited.pop();
        Ok(())
    }
}

/// Hook integration for FAN resolution.
pub struct HookFanResolver;

impl HookFanResolver {
    /// Resolve FAN to HookDescriptor.
    pub fn resolve_to_hook<'a>(
        registry: &'a FanRegistry<'a>,
        fan: &str,
        version: Version,
    ) -> Result<HookDescriptor, FanError> {
        let rrp = FanResolver::resolve_fan_default(registry, fan, version)?;
        Ok(HookDescriptor::from_rrp(rrp))
    }
}

/// Placeholder for HookDescriptor integration.
#[derive(Debug)]
pub struct HookDescriptor {
    pub rrp: String,
    pub hook_type: String,
}

impl HookDescriptor {
    pub fn from_rrp(rrp: &str) -> Self {
        Self {
            rrp: String::from(rrp),
            hook_type: String::from("unknown"),
        }
    }
}
