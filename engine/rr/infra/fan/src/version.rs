/// FAN Versioning - Canonical SemVer-lite implementation
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Version {
    pub major: u8,
    pub minor: u8,
}

impl Version {
    /// Create new version
    pub const fn new(major: u8, minor: u8) -> Self {
        Self { major, minor }
    }

    /// Check compatibility with another version
    pub const fn is_compatible(&self, other: &Version) -> bool {
        self.major == other.major
    }

    /// Check if this version is newer than another
    pub const fn is_newer_than(&self, other: &Version) -> bool {
        self.major > other.major || (self.major == other.major && self.minor > other.minor)
    }
}

impl Default for Version {
    fn default() -> Self {
        Self::new(1, 0)
    }
}
