use alloc::vec::Vec;

use crate::error::FanError;
use crate::runtime::RuntimeTarget;

/// Canonical alias URI parts: partner.domain.engine.feature.version
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AliasParts<'a> {
    pub partner: &'a str,
    pub domain: &'a str,
    pub engine: &'a str,
    pub feature: &'a str,
    pub version: &'a str,
}

pub fn parse_alias_uri<'a>(alias_uri: &'a str) -> Result<AliasParts<'a>, FanError> {
    let normalized = strip_sigil(alias_uri);
    let parts: Vec<&str> = normalized.split('.').collect();
    if parts.len() != 5 || parts.iter().any(|segment| segment.is_empty()) {
        return Err(FanError::AliasInvalid);
    }

    Ok(AliasParts {
        partner: parts[0],
        domain: parts[1],
        engine: parts[2],
        feature: parts[3],
        version: parts[4],
    })
}

pub fn strip_sigil(alias_uri: &str) -> &str {
    match alias_uri.as_bytes().first().copied() {
        Some(b'@' | b'?' | b'&' | b'$' | b'#' | b'~') => &alias_uri[1..],
        _ => alias_uri,
    }
}

pub fn alias_matches_runtime(parts: &AliasParts<'_>, runtime: RuntimeTarget) -> bool {
    parts.engine == runtime.as_str()
}
