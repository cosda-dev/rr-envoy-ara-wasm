use core::fmt;

pub type PFID = [u8; 16];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FanType {
    Execute,
    Knowledge,
    Media3D,
    Storage,
    RuleContract,
    Surface,
}

impl FanType {
    pub const fn sigil(self) -> char {
        match self {
            FanType::Execute => '@',
            FanType::Knowledge => '?',
            FanType::Media3D => '&',
            FanType::Storage => '$',
            FanType::RuleContract => '#',
            FanType::Surface => '~',
        }
    }

    pub const fn from_sigil(sigil: char) -> Option<Self> {
        match sigil {
            '@' => Some(FanType::Execute),
            '?' => Some(FanType::Knowledge),
            '&' => Some(FanType::Media3D),
            '$' => Some(FanType::Storage),
            '#' => Some(FanType::RuleContract),
            '~' => Some(FanType::Surface),
            _ => None,
        }
    }
}

pub fn parse_typed_alias(alias: &str) -> Result<(FanType, &str), ResolveError> {
    let mut chars = alias.chars();
    let sigil = chars.next().ok_or(ResolveError::InvalidAlias)?;
    let kind = FanType::from_sigil(sigil).ok_or(ResolveError::UnknownFanType)?;
    let body = chars.as_str();
    if body.is_empty() {
        return Err(ResolveError::InvalidAlias);
    }
    Ok((kind, body))
}

#[derive(Clone, Copy)]
pub struct Provider {
    pub pfid: PFID,
    pub latency: u64,
    pub fee: u64,
    pub reliability: u64,
    pub active: bool,
}

#[derive(Clone, Copy)]
pub struct Policy {
    pub w_latency: u64,
    pub w_fee: u64,
    pub w_reliability: u64,
    pub max_latency: u64,
    pub max_fee: u64,
}

#[derive(Clone, Copy)]
pub struct ResolutionResult {
    pub selected: PFID,
    pub score: u128,
    pub trace_hash: [u8; 32],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResolveError {
    EmptyProviders,
    PolicyInvalid,
    ProvidersNotSorted,
    NoCandidate,
    InvalidAlias,
    UnknownFanType,
    AliasNotFound,
    DuplicateAlias,
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResolveError::EmptyProviders => write!(f, "empty providers"),
            ResolveError::PolicyInvalid => write!(f, "invalid policy"),
            ResolveError::ProvidersNotSorted => write!(f, "providers are not sorted"),
            ResolveError::NoCandidate => write!(f, "no candidate matched"),
            ResolveError::InvalidAlias => write!(f, "invalid FAN alias"),
            ResolveError::UnknownFanType => write!(f, "unknown FAN type/sigil"),
            ResolveError::AliasNotFound => write!(f, "alias not found"),
            ResolveError::DuplicateAlias => write!(f, "duplicate alias"),
        }
    }
}
