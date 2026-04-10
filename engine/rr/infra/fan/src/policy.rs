use crate::version::Version;

/// Version Resolution Policy - Canonical governance rules
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VersionPolicy {
    /// Exact version match only
    Strict,
    /// Compatible major version
    Compatible,
    /// Latest available version
    Latest,
}

impl Default for VersionPolicy {
    fn default() -> Self {
        Self::Compatible
    }
}

/// Policy enforcement engine
pub struct PolicyEngine;

impl PolicyEngine {
    /// Enforce version policy
    pub fn enforce_policy(
        requested: Version,
        actual: Version,
        policy: VersionPolicy,
    ) -> bool {
        match policy {
            VersionPolicy::Strict => requested == actual,
            VersionPolicy::Compatible => requested.major == actual.major,
            VersionPolicy::Latest => actual >= requested,
        }
    }

    /// Validate FAN entry against policy
    pub fn validate_entry(
        entry: &crate::registry::FanEntry,
        _policy: VersionPolicy,
    ) -> bool {
        if entry.deprecated {
            return false;
        }

        // Additional policy checks can be added here
        // e.g., signature validation, expiration checks, etc.
        true
    }

    /// Check if version upgrade is allowed
    pub fn can_upgrade(
        current: Version,
        target: Version,
        allow_major_upgrade: bool,
    ) -> bool {
        if target.major > current.major {
            allow_major_upgrade
        } else if target.major == current.major {
            target.minor >= current.minor
        } else {
            false // Downgrade not allowed
        }
    }
}

/// Deprecation policy
pub struct DeprecationPolicy {
    pub allow_use_of_deprecated: bool,
    pub warning_threshold_days: u32,
}

impl Default for DeprecationPolicy {
    fn default() -> Self {
        Self {
            allow_use_of_deprecated: false,
            warning_threshold_days: 30,
        }
    }
}
