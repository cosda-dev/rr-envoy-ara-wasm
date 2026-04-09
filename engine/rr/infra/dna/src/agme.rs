//! agme.rs — AGME canonical declarations for IME governance.
//!
//! Scope:
//! - AGME data and validation in DNA layer only.
//! - Rules in this module apply to IME resolution/execution planning.
//! - This module intentionally does not hook into runtime execution paths.

use crate::authority::AuthorityLevel;

/// Domain of a Mother Engine in IME catalog.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImeDomain {
    As = 0,
    Ti = 1,
    Pi = 2,
}

/// Seal ceiling declared by AGME for each IME.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SealCeiling {
    Mod = 0,
    Core = 1,
}

/// Canonical IME ids (17 Mother Engines in current RR infra canon).
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ImeCode {
    As = 0,
    I = 1,
    A = 2,
    E = 3,
    K = 4,
    Rc = 5,
    C = 6,
    B = 7,
    U = 8,
    M = 9,
    G = 10,
    R = 11,
    P = 12,
    V = 13,
    S = 14,
    F = 15,
    Io = 16,
}

impl ImeCode {
    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::As => "as",
            Self::I => "i",
            Self::A => "a",
            Self::E => "e",
            Self::K => "k",
            Self::Rc => "rc",
            Self::C => "c",
            Self::B => "b",
            Self::U => "u",
            Self::M => "m",
            Self::G => "g",
            Self::R => "r",
            Self::P => "p",
            Self::V => "v",
            Self::S => "s",
            Self::F => "f",
            Self::Io => "io",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "as" => Some(Self::As),
            "i" => Some(Self::I),
            "a" => Some(Self::A),
            "e" => Some(Self::E),
            "k" => Some(Self::K),
            "rc" => Some(Self::Rc),
            "c" => Some(Self::C),
            "b" => Some(Self::B),
            "u" => Some(Self::U),
            "m" => Some(Self::M),
            "g" => Some(Self::G),
            "r" => Some(Self::R),
            "p" => Some(Self::P),
            "v" => Some(Self::V),
            "s" => Some(Self::S),
            "f" => Some(Self::F),
            "io" => Some(Self::Io),
            _ => None,
        }
    }
}

/// AGME catalog entry for one IME.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImeSpec {
    pub code: ImeCode,
    pub domain: ImeDomain,
    pub royal: bool,
    pub seal_ceiling: SealCeiling,
    pub io_interface_prefix: &'static str,
    pub mandatory_rfn: &'static [&'static str],
}

const RFN_AUDIT: &[&str] = &["g.audit.trail"];
const RFN_ECON_AUDIT: &[&str] = &["e.meter.check", "g.audit.trail"];
const RFN_TOOL_NKC: &[&str] = &["u.tool.seal", "f.nkc.check"];
const RFN_ACM_AUDIT: &[&str] = &["g.acm.validate", "g.audit.trail"];
const RFN_IO: &[&str] = &["e.meter.check", "io.gate.validate", "g.audit.trail"];
const RFN_RESOURCE: &[&str] = &["e.meter.check", "g.audit.trail"];
const RFN_KERNEL: &[&str] = &["r.rmb.create", "f.nkc.check"];
const RFN_STORAGE: &[&str] = &["u.tool.seal", "g.audit.trail"];
const RFN_CONSTITUTION: &[&str] = &["u.tool.seal", "s.pl.write"];
const RFN_CONNECTIVITY: &[&str] = &["e.meter.check"];
const RFN_BRIDGE: &[&str] = &["b.amo.verify", "r.rmb.create"];
const RFN_MANIFEST: &[&str] = &["u.tool.seal", "s.pl.write"];
const RFN_PARTICLE: &[&str] = &["f.nkc.check", "u.tool.seal"];
const RFN_VIRTUAL: &[&str] = &["r.rmb.create", "e.meter.check"];
const RFN_FIXER: &[&str] = &["f.nkc.check", "g.audit.trail"];
const RFN_IDENTITY: &[&str] = &["f.nkc.check", "s.pl.write"];
const RFN_AUTHORITY: &[&str] = &["g.acm.validate", "g.audit.trail"];

pub const IME_CATALOG: [ImeSpec; 17] = [
    ImeSpec {
        code: ImeCode::As,
        domain: ImeDomain::As,
        royal: true,
        seal_ceiling: SealCeiling::Core,
        io_interface_prefix: "auth.v1.*",
        mandatory_rfn: RFN_AUDIT,
    },
    ImeSpec {
        code: ImeCode::I,
        domain: ImeDomain::As,
        royal: true,
        seal_ceiling: SealCeiling::Core,
        io_interface_prefix: "identity.v1.*",
        mandatory_rfn: RFN_IDENTITY,
    },
    ImeSpec {
        code: ImeCode::A,
        domain: ImeDomain::As,
        royal: true,
        seal_ceiling: SealCeiling::Core,
        io_interface_prefix: "auth.v1.*",
        mandatory_rfn: RFN_AUTHORITY,
    },
    ImeSpec {
        code: ImeCode::E,
        domain: ImeDomain::As,
        royal: false,
        seal_ceiling: SealCeiling::Mod,
        io_interface_prefix: "economy.v1.*",
        mandatory_rfn: RFN_ECON_AUDIT,
    },
    ImeSpec {
        code: ImeCode::K,
        domain: ImeDomain::Ti,
        royal: true,
        seal_ceiling: SealCeiling::Core,
        io_interface_prefix: "kernel.v1.*",
        mandatory_rfn: RFN_KERNEL,
    },
    ImeSpec {
        code: ImeCode::Rc,
        domain: ImeDomain::Ti,
        royal: false,
        seal_ceiling: SealCeiling::Mod,
        io_interface_prefix: "rule.v1.*",
        mandatory_rfn: RFN_CONSTITUTION,
    },
    ImeSpec {
        code: ImeCode::C,
        domain: ImeDomain::Ti,
        royal: false,
        seal_ceiling: SealCeiling::Mod,
        io_interface_prefix: "transport.v1.*",
        mandatory_rfn: RFN_CONNECTIVITY,
    },
    ImeSpec {
        code: ImeCode::B,
        domain: ImeDomain::Ti,
        royal: false,
        seal_ceiling: SealCeiling::Mod,
        io_interface_prefix: "bridge.v1.*",
        mandatory_rfn: RFN_BRIDGE,
    },
    ImeSpec {
        code: ImeCode::U,
        domain: ImeDomain::Ti,
        royal: false,
        seal_ceiling: SealCeiling::Mod,
        io_interface_prefix: "sys.v1.*",
        mandatory_rfn: RFN_TOOL_NKC,
    },
    ImeSpec {
        code: ImeCode::M,
        domain: ImeDomain::Ti,
        royal: false,
        seal_ceiling: SealCeiling::Mod,
        io_interface_prefix: "manifest.v1.*",
        mandatory_rfn: RFN_MANIFEST,
    },
    ImeSpec {
        code: ImeCode::G,
        domain: ImeDomain::Ti,
        royal: false,
        seal_ceiling: SealCeiling::Mod,
        io_interface_prefix: "governance.v1.*",
        mandatory_rfn: RFN_ACM_AUDIT,
    },
    ImeSpec {
        code: ImeCode::R,
        domain: ImeDomain::Pi,
        royal: true,
        seal_ceiling: SealCeiling::Core,
        io_interface_prefix: "resource.v1.*",
        mandatory_rfn: RFN_RESOURCE,
    },
    ImeSpec {
        code: ImeCode::P,
        domain: ImeDomain::Pi,
        royal: false,
        seal_ceiling: SealCeiling::Mod,
        io_interface_prefix: "particle.v1.*",
        mandatory_rfn: RFN_PARTICLE,
    },
    ImeSpec {
        code: ImeCode::V,
        domain: ImeDomain::Pi,
        royal: false,
        seal_ceiling: SealCeiling::Mod,
        io_interface_prefix: "virtual.v1.*",
        mandatory_rfn: RFN_VIRTUAL,
    },
    ImeSpec {
        code: ImeCode::S,
        domain: ImeDomain::Pi,
        royal: true,
        seal_ceiling: SealCeiling::Core,
        io_interface_prefix: "storage.v1.*",
        mandatory_rfn: RFN_STORAGE,
    },
    ImeSpec {
        code: ImeCode::F,
        domain: ImeDomain::Pi,
        royal: false,
        seal_ceiling: SealCeiling::Mod,
        io_interface_prefix: "repair.v1.*",
        mandatory_rfn: RFN_FIXER,
    },
    ImeSpec {
        code: ImeCode::Io,
        domain: ImeDomain::Ti,
        royal: true,
        seal_ceiling: SealCeiling::Core,
        io_interface_prefix: "all",
        mandatory_rfn: RFN_IO,
    },
];

/// AGME invariants applied by IME gate.
pub const AGME_IME_INVARIANTS: [&str; 4] = [
    "No Mother may self-define its Nature",
    "No Macro may exceed Mother Nature",
    "No Atom may escape Macro Lineage",
    "No Authority may override AGME Nature",
];

/// Canonical execute claim sent to AGME IME gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImeExecutionClaim {
    pub ime: ImeCode,
    pub caller_level: AuthorityLevel,
    pub requested_level: AuthorityLevel,
    pub requested_seal: SealCeiling,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgmeImeViolation {
    AuthorityMonotonicity,
    SealCeilingExceeded,
}

/// Return canonical IME spec.
pub fn canonical_ime_spec(code: ImeCode) -> ImeSpec {
    // 17 entries: linear scan keeps no_std footprint minimal.
    for item in IME_CATALOG {
        if item.code == code {
            return item;
        }
    }
    // Unreachable as long as enum + catalog stay in lockstep.
    IME_CATALOG[0]
}

/// AGME validation gate for IME requests.
///
/// Rules:
/// - Authority never increases spontaneously.
/// - Requested seal cannot exceed IME seal ceiling.
pub fn validate_ime_claim(claim: ImeExecutionClaim) -> Result<ImeSpec, AgmeImeViolation> {
    let spec = canonical_ime_spec(claim.ime);

    // In rr-infra authority ladder, smaller discriminant means stronger authority.
    if claim.requested_level < claim.caller_level {
        return Err(AgmeImeViolation::AuthorityMonotonicity);
    }

    if claim.requested_seal > spec.seal_ceiling {
        return Err(AgmeImeViolation::SealCeilingExceeded);
    }

    Ok(spec)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ime_code_from_str() {
        assert_eq!(ImeCode::from_str("io"), Some(ImeCode::Io));
        assert_eq!(ImeCode::from_str("k"), Some(ImeCode::K));
        assert_eq!(ImeCode::from_str("unknown"), None);
    }

    #[test]
    fn claim_rejects_authority_escalation() {
        let claim = ImeExecutionClaim {
            ime: ImeCode::K,
            caller_level: AuthorityLevel::L3Partner,
            requested_level: AuthorityLevel::L1Hace,
            requested_seal: SealCeiling::Core,
        };
        let verdict = validate_ime_claim(claim);
        assert_eq!(verdict, Err(AgmeImeViolation::AuthorityMonotonicity));
    }

    #[test]
    fn claim_rejects_seal_overflow() {
        let claim = ImeExecutionClaim {
            ime: ImeCode::E,
            caller_level: AuthorityLevel::L3Partner,
            requested_level: AuthorityLevel::L3Partner,
            requested_seal: SealCeiling::Core,
        };
        let verdict = validate_ime_claim(claim);
        assert_eq!(verdict, Err(AgmeImeViolation::SealCeilingExceeded));
    }

    #[test]
    fn claim_accepts_valid_request() {
        let claim = ImeExecutionClaim {
            ime: ImeCode::Io,
            caller_level: AuthorityLevel::L1Hace,
            requested_level: AuthorityLevel::L1Hace,
            requested_seal: SealCeiling::Core,
        };
        let verdict = validate_ime_claim(claim);
        assert!(verdict.is_ok());
    }
}
