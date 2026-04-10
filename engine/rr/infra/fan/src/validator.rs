use alloc::collections::BTreeSet;

use crate::alias::{alias_matches_runtime, parse_alias_uri};
use crate::error::FanError;
use crate::registry::FanEntry;

/// Registry-wide validation report.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ValidationReport {
    pub scanned: usize,
    pub conflicts: usize,
}

/// FBI gatekeeper and schema validator.
pub struct FanRegistryValidator;

impl FanRegistryValidator {
    pub fn validate_entry(entry: &FanEntry<'_>) -> Result<(), FanError> {
        let alias = parse_alias_uri(entry.alias_uri)?;
        if !alias_matches_runtime(&alias, entry.runtime) {
            return Err(FanError::AliasConflict);
        }

        // Minimal FBI gate: require prefix and engine token presence.
        if !entry.fbi_id.starts_with("FBI://") {
            return Err(FanError::InvalidFormat);
        }
        if !entry.fbi_id.contains(alias.engine) {
            return Err(FanError::AccessDenied);
        }
        Ok(())
    }

    pub fn detect_conflicts(entries: &[FanEntry<'_>]) -> ValidationReport {
        let mut seen = BTreeSet::new();
        let mut conflicts = 0usize;

        for entry in entries {
            let key = (entry.alias_uri, entry.name, entry.version.major, entry.version.minor);
            if !seen.insert(key) {
                conflicts += 1;
            }
        }

        ValidationReport {
            scanned: entries.len(),
            conflicts,
        }
    }

    pub fn validate_all(entries: &[FanEntry<'_>]) -> Result<ValidationReport, FanError> {
        for entry in entries {
            Self::validate_entry(entry)?;
        }
        Ok(Self::detect_conflicts(entries))
    }
}
