use crate::version::Version;

/// Dependency strength in FAN execution graph.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DependencyType {
    /// Must resolve before execution can continue.
    Strict,
    /// Can be resolved lazily on demand.
    Optional,
}

/// Canonical FAN dependency declaration.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FanDependency<'a> {
    pub fan: &'a str,
    pub version: Version,
    pub dep_type: DependencyType,
    /// Deterministic lock for the exact resolved version.
    pub version_lock: Option<Version>,
}

impl<'a> FanDependency<'a> {
    pub const fn strict(fan: &'a str, version: Version) -> Self {
        Self {
            fan,
            version,
            dep_type: DependencyType::Strict,
            version_lock: None,
        }
    }

    pub const fn optional(fan: &'a str, version: Version) -> Self {
        Self {
            fan,
            version,
            dep_type: DependencyType::Optional,
            version_lock: None,
        }
    }

    pub const fn with_version_lock(mut self, lock: Version) -> Self {
        self.version_lock = Some(lock);
        self
    }
}
