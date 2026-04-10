#![allow(clippy::module_name_repetitions)]

use crate::types::ResolveError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallKind<'a> {
    Canonical { name: &'a str, payload: &'a str },
    Shortcut { short_name: &'a str, payload: &'a str },
}

#[inline]
fn split_args(raw: &str) -> Option<(&str, &str)> {
    let mut depth = 0usize;
    for (i, ch) in raw.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                let left = raw[..i].trim();
                let right = raw[i + 1..].trim();
                return Some((left, right));
            }
            _ => {}
        }
    }
    None
}

/// Parse `@fan(name, payload)` or shortcut `@name(payload)`.
pub fn parse_call<'a>(input: &'a str) -> Result<CallKind<'a>, ResolveError> {
    let src = input.trim();
    if !src.starts_with('@') || !src.ends_with(')') {
        return Err(ResolveError::PolicyInvalid);
    }

    let open = src.find('(').ok_or(ResolveError::PolicyInvalid)?;
    let head = &src[1..open];
    let body = &src[open + 1..src.len() - 1];

    if head == "fan" {
        let (name, payload) = split_args(body).ok_or(ResolveError::PolicyInvalid)?;
        if name.is_empty() {
            return Err(ResolveError::PolicyInvalid);
        }
        return Ok(CallKind::Canonical { name, payload });
    }

    if head.is_empty() {
        return Err(ResolveError::PolicyInvalid);
    }

    Ok(CallKind::Shortcut {
        short_name: head,
        payload: body.trim(),
    })
}

pub fn is_wildcard_pattern(name: &str) -> bool {
    name.starts_with("*.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{parse_typed_alias, FanType};

    #[test]
    fn parse_canonical() {
        let call = parse_call("@fan(hacex.core.rac.v1, {x:1})").unwrap();
        assert!(matches!(
            call,
            CallKind::Canonical {
                name: "hacex.core.rac.v1",
                payload: "{x:1}"
            }
        ));
    }

    #[test]
    fn parse_shortcut() {
        let call = parse_call("@rac({x:1})").unwrap();
        assert!(matches!(
            call,
            CallKind::Shortcut {
                short_name: "rac",
                payload: "{x:1}"
            }
        ));
    }

    #[test]
    fn typed_alias_parsing_supports_multi_artifact_sigils() {
        let (kind, body) = parse_typed_alias("&hacex.world.model.v1").unwrap();
        assert_eq!(kind, FanType::Media3D);
        assert_eq!(body, "hacex.world.model.v1");
    }
}
