use alloc::vec::Vec;

use crate::types::{parse_typed_alias, FanType, ResolveError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanonicalFan<'a> {
    pub alias: &'a str,
    pub fan_type: FanType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LatestAlias<'a> {
    pub short_name: &'a str,
    pub canonical_alias: &'a str,
    pub fan_type: FanType,
}

/// FAN typed registry for canonical aliases and latest shortcuts.
pub struct FanTypeRegistry<'a> {
    canonicals: Vec<CanonicalFan<'a>>,
    latest: Vec<LatestAlias<'a>>,
}

impl<'a> FanTypeRegistry<'a> {
    pub fn new() -> Self {
        Self {
            canonicals: Vec::new(),
            latest: Vec::new(),
        }
    }

    pub fn register_canonical(&mut self, alias: &'a str) -> Result<(), ResolveError> {
        let (fan_type, _body) = parse_typed_alias(alias)?;
        if self.canonicals.iter().any(|e| e.alias == alias) {
            return Err(ResolveError::DuplicateAlias);
        }
        self.canonicals.push(CanonicalFan { alias, fan_type });
        Ok(())
    }

    pub fn register_latest(
        &mut self,
        short_name: &'a str,
        canonical_alias: &'a str,
    ) -> Result<(), ResolveError> {
        let (fan_type, _body) = parse_typed_alias(canonical_alias)?;
        if self.latest.iter().any(|e| e.short_name == short_name) {
            return Err(ResolveError::DuplicateAlias);
        }
        self.latest.push(LatestAlias {
            short_name,
            canonical_alias,
            fan_type,
        });
        Ok(())
    }

    pub fn resolve_shortcut(&self, short_name: &str) -> Result<CanonicalFan<'a>, ResolveError> {
        let entry = self
            .latest
            .iter()
            .find(|e| e.short_name == short_name)
            .ok_or(ResolveError::AliasNotFound)?;
        Ok(CanonicalFan {
            alias: entry.canonical_alias,
            fan_type: entry.fan_type,
        })
    }

    pub fn resolve_canonical(&self, alias: &str) -> Result<CanonicalFan<'a>, ResolveError> {
        self.canonicals
            .iter()
            .find(|e| e.alias == alias)
            .copied()
            .ok_or(ResolveError::AliasNotFound)
    }
}

impl<'a> Default for FanTypeRegistry<'a> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::FanType;

    #[test]
    fn register_and_resolve_shortcut() {
        let mut reg = FanTypeRegistry::new();
        reg.register_canonical("@hacex.core.rac.v1").unwrap();
        reg.register_latest("rac", "@hacex.core.rac.v1").unwrap();

        let resolved = reg.resolve_shortcut("rac").unwrap();
        assert_eq!(resolved.alias, "@hacex.core.rac.v1");
        assert_eq!(resolved.fan_type, FanType::Execute);
    }

    #[test]
    fn sigil_types_are_tracked() {
        let mut reg = FanTypeRegistry::new();
        reg.register_canonical("?hacex.legal.know.v1").unwrap();
        let resolved = reg.resolve_canonical("?hacex.legal.know.v1").unwrap();
        assert_eq!(resolved.fan_type, FanType::Knowledge);
    }
}
