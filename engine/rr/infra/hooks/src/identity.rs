//! Canonical artifact identity for infra-hooks.
//! Governs FAN/FAH/FAP/RRP coherence before hook execution.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HookArtifactIdentity<'a> {
    pub fan: &'a str,
    pub io_spec: &'a str,
    pub base: &'a str,
    pub fap: &'a str,
    pub rrp: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentityError {
    EmptyFan,
    InvalidFan,
    EmptyIoSpec,
    EmptyBase,
    InvalidFap,
    InvalidRrp,
}

impl<'a> HookArtifactIdentity<'a> {
    pub fn validate(&self) -> Result<(), IdentityError> {
        if self.fan.is_empty() {
            return Err(IdentityError::EmptyFan);
        }
        if !looks_like_dotted_name(self.fan) {
            return Err(IdentityError::InvalidFan);
        }
        if self.io_spec.is_empty() {
            return Err(IdentityError::EmptyIoSpec);
        }
        if self.base.is_empty() {
            return Err(IdentityError::EmptyBase);
        }
        if !self.fap.starts_with("ha:/") || self.fap.len() < 6 {
            return Err(IdentityError::InvalidFap);
        }
        if !looks_like_resource_path(self.rrp) {
            return Err(IdentityError::InvalidRrp);
        }
        Ok(())
    }

    /// FAH canonical derivation requested for infra-hooks:
    /// FAH = hash(io_spec, fan, base)
    pub fn compute_fah(&self) -> Result<[u8; 32], IdentityError> {
        self.validate()?;
        Ok(digest32(&[
            b"rr.infra.hooks.fah.v1",
            self.io_spec.as_bytes(),
            self.fan.as_bytes(),
            self.base.as_bytes(),
        ]))
    }

    /// Extra deterministic fingerprint for execution route integrity:
    /// route = hash(fan, fap, rrp)
    pub fn route_fingerprint(&self) -> Result<[u8; 32], IdentityError> {
        self.validate()?;
        Ok(digest32(&[
            b"rr.infra.hooks.route.v1",
            self.fan.as_bytes(),
            self.fap.as_bytes(),
            self.rrp.as_bytes(),
        ]))
    }
}

pub(crate) fn digest32(parts: &[&[u8]]) -> [u8; 32] {
    // no_std deterministic digest helper (FNV-1a lanes).
    const FNV_OFFSET: u64 = 0xcbf29ce484222325;
    const FNV_PRIME: u64 = 0x100000001b3;

    fn fnv64(seed: u64, input: &[u8]) -> u64 {
        let mut state = seed;
        for &b in input {
            state ^= u64::from(b);
            state = state.wrapping_mul(FNV_PRIME);
        }
        state
    }

    let mut lanes = [FNV_OFFSET; 4];
    for (idx, part) in parts.iter().enumerate() {
        let lane = idx % 4;
        lanes[lane] = fnv64(lanes[lane] ^ (idx as u64), part);
    }

    let mut out = [0u8; 32];
    for (i, lane) in lanes.iter().enumerate() {
        out[i * 8..(i + 1) * 8].copy_from_slice(&lane.to_le_bytes());
    }
    out
}

fn looks_like_dotted_name(input: &str) -> bool {
    if input.starts_with('.') || input.ends_with('.') {
        return false;
    }
    let mut segments = 0usize;
    for seg in input.split('.') {
        if seg.is_empty() {
            return false;
        }
        if !seg
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        {
            return false;
        }
        segments += 1;
    }
    segments >= 2
}

fn looks_like_resource_path(input: &str) -> bool {
    input.starts_with("t:/")
        || input.starts_with("ha:/")
        || input.starts_with("rr://")
        || input.starts_with('/')
}

#[cfg(test)]
mod tests {
    use super::HookArtifactIdentity;

    #[test]
    fn fah_is_deterministic() {
        let id = HookArtifactIdentity {
            fan: "u.tool.html_clean",
            io_spec: "abi:cbor-v1",
            base: "wasm32-unknown-unknown",
            fap: "ha:/e/rr/infra/hooks/html_clean",
            rrp: "t:/hace/engine/rr/infra/hooks/artifacts/html_clean.wasm",
        };
        let a = id.compute_fah().unwrap();
        let b = id.compute_fah().unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn rejects_bad_fan() {
        let id = HookArtifactIdentity {
            fan: "INVALID FAN",
            io_spec: "abi:cbor-v1",
            base: "wasm32-unknown-unknown",
            fap: "ha:/e/rr/infra/hooks/html_clean",
            rrp: "t:/hace/engine/rr/infra/hooks/artifacts/html_clean.wasm",
        };
        assert!(id.compute_fah().is_err());
    }
}
