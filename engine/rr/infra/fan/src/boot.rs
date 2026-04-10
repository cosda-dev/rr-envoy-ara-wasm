use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::error::FanError;
use crate::registry::FanEntry;
use crate::validator::FanRegistryValidator;

/// O(1)-ready boot index snapshot.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct BootIndex<'a> {
    pub alias_index: BTreeMap<&'a str, (&'a str, &'a str)>,
    pub dag_prewarm: Vec<&'a str>,
}

/// Build alias index and detect conflicts before runtime starts.
pub struct BootIndexBuilder;

impl BootIndexBuilder {
    pub fn build<'a>(entries: &'a [FanEntry<'a>]) -> Result<BootIndex<'a>, FanError> {
        let report = FanRegistryValidator::validate_all(entries)?;
        if report.conflicts > 0 {
            return Err(FanError::AliasConflict);
        }

        let mut alias_index = BTreeMap::new();
        let mut dag_prewarm = Vec::new();

        for entry in entries {
            alias_index.insert(entry.alias_uri, (entry.name, entry.rrp));
            if !entry.dependencies.is_empty() {
                dag_prewarm.push(entry.alias_uri);
            }
        }

        Ok(BootIndex {
            alias_index,
            dag_prewarm,
        })
    }
}
