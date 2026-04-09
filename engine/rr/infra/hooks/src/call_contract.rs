//! Multi-runtime FAN call contract.
//! Adds ARA capability enforcement + isolation policy + deterministic ordering.

extern crate alloc;

use alloc::vec::Vec;
use core::cmp::Ordering;

use crate::identity::{digest32, HookArtifactIdentity};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeKind {
    Rust,
    Python,
    Wasm,
    Php,
    Typescript,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectMode {
    RacAbi,
    RacFfi,
    LocalAbi,
    LocalFfi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IsolationLevel {
    Strict,
    Medium,
    Unsafe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FanCallContract<'a> {
    pub identity: HookArtifactIdentity<'a>,
    pub runtime: RuntimeKind,
    pub mode: ConnectMode,
    pub abi_id: Option<&'a str>,
    pub ffi_symbol: Option<&'a str>,
    pub rac_endpoint: Option<&'a str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capability<'a> {
    pub allowed_fans: &'a [&'a str],
    pub allowed_modes: &'a [ConnectMode],
    pub max_isolation: IsolationLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FanCallEvent<'a> {
    pub contract: FanCallContract<'a>,
    pub nonce: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallContractError {
    Identity(super::identity::IdentityError),
    MissingAbiId,
    MissingFfiSymbol,
    MissingRacEndpoint,
    InvalidRacEndpoint,
    RuntimeModeMismatch,
    UnauthorizedFan,
    UnauthorizedMode,
    IsolationViolation,
    ReplayDetected,
}

impl From<super::identity::IdentityError> for CallContractError {
    fn from(value: super::identity::IdentityError) -> Self {
        Self::Identity(value)
    }
}

impl<'a> FanCallContract<'a> {
    pub fn validate(&self) -> Result<(), CallContractError> {
        self.identity.validate()?;

        match self.mode {
            ConnectMode::RacAbi => {
                self.require_abi()?;
                self.require_rac()?;
            }
            ConnectMode::RacFfi => {
                self.require_ffi()?;
                self.require_rac()?;
            }
            ConnectMode::LocalAbi => self.require_abi()?,
            ConnectMode::LocalFfi => self.require_ffi()?,
        }

        if let Some(endpoint) = self.rac_endpoint {
            if !endpoint.starts_with("rac://") {
                return Err(CallContractError::InvalidRacEndpoint);
            }
        }

        match self.runtime {
            RuntimeKind::Wasm => {
                if matches!(self.mode, ConnectMode::RacFfi | ConnectMode::LocalFfi) {
                    return Err(CallContractError::RuntimeModeMismatch);
                }
            }
            RuntimeKind::Python | RuntimeKind::Php | RuntimeKind::Typescript => {
                if matches!(self.mode, ConnectMode::LocalAbi | ConnectMode::LocalFfi) {
                    return Err(CallContractError::RuntimeModeMismatch);
                }
            }
            RuntimeKind::Rust => {}
        }

        Ok(())
    }

    pub fn isolation_level(&self) -> IsolationLevel {
        match (self.runtime, self.mode) {
            (RuntimeKind::Wasm, _) => IsolationLevel::Strict,
            (_, ConnectMode::RacAbi | ConnectMode::LocalAbi) => IsolationLevel::Medium,
            (_, ConnectMode::RacFfi | ConnectMode::LocalFfi) => IsolationLevel::Unsafe,
        }
    }

    pub fn enforce_capability(&self, cap: &Capability<'_>) -> Result<(), CallContractError> {
        if !cap.allowed_fans.iter().any(|fan| *fan == self.identity.fan) {
            return Err(CallContractError::UnauthorizedFan);
        }
        if !cap.allowed_modes.contains(&self.mode) {
            return Err(CallContractError::UnauthorizedMode);
        }
        if self.isolation_level() > cap.max_isolation {
            return Err(CallContractError::IsolationViolation);
        }
        Ok(())
    }

    /// Deterministic key for E2E routing and audit.
    pub fn e2e_fingerprint(&self) -> Result<[u8; 32], CallContractError> {
        self.validate()?;
        Ok(digest32(&[
            b"rr.infra.hooks.e2e.v2",
            self.identity.fan.as_bytes(),
            runtime_name(self.runtime).as_bytes(),
            mode_name(self.mode).as_bytes(),
            self.abi_id.unwrap_or("").as_bytes(),
            self.ffi_symbol.unwrap_or("").as_bytes(),
            self.rac_endpoint.unwrap_or("").as_bytes(),
            self.identity.fap.as_bytes(),
            self.identity.rrp.as_bytes(),
        ]))
    }

    fn require_abi(&self) -> Result<(), CallContractError> {
        if self.abi_id.is_none() {
            return Err(CallContractError::MissingAbiId);
        }
        Ok(())
    }

    fn require_ffi(&self) -> Result<(), CallContractError> {
        if self.ffi_symbol.is_none() {
            return Err(CallContractError::MissingFfiSymbol);
        }
        Ok(())
    }

    fn require_rac(&self) -> Result<(), CallContractError> {
        if self.rac_endpoint.is_none() {
            return Err(CallContractError::MissingRacEndpoint);
        }
        Ok(())
    }
}

pub fn canonicalize_calls<'a>(calls: &mut [FanCallEvent<'a>]) {
    calls.sort_by(|a, b| {
        match a.contract.identity.fan.cmp(b.contract.identity.fan) {
            Ordering::Equal => match a.contract.identity.fap.cmp(b.contract.identity.fap) {
                Ordering::Equal => a.contract.identity.rrp.cmp(b.contract.identity.rrp),
                ord => ord,
            },
            ord => ord,
        }
    });
}

#[derive(Debug, Default)]
pub struct NonceTracker {
    seen: Vec<u64>,
}

impl NonceTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn check_and_insert(&mut self, nonce: u64) -> Result<(), CallContractError> {
        if self.seen.contains(&nonce) {
            return Err(CallContractError::ReplayDetected);
        }
        self.seen.push(nonce);
        Ok(())
    }
}

pub fn validate_and_prepare<'a>(
    calls: &mut [FanCallEvent<'a>],
    capability: &Capability<'_>,
    nonce_tracker: &mut NonceTracker,
) -> Result<(), CallContractError> {
    canonicalize_calls(calls);

    for call in calls.iter() {
        call.contract.validate()?;
        call.contract.enforce_capability(capability)?;
        nonce_tracker.check_and_insert(call.nonce)?;
    }
    Ok(())
}

fn runtime_name(v: RuntimeKind) -> &'static str {
    match v {
        RuntimeKind::Rust => "rust",
        RuntimeKind::Python => "python",
        RuntimeKind::Wasm => "wasm",
        RuntimeKind::Php => "php",
        RuntimeKind::Typescript => "typescript",
    }
}

fn mode_name(v: ConnectMode) -> &'static str {
    match v {
        ConnectMode::RacAbi => "rac+abi",
        ConnectMode::RacFfi => "rac+ffi",
        ConnectMode::LocalAbi => "local+abi",
        ConnectMode::LocalFfi => "local+ffi",
    }
}

#[cfg(test)]
mod tests {
    use crate::identity::HookArtifactIdentity;

    use super::{
        canonicalize_calls, Capability, ConnectMode, FanCallContract, FanCallEvent, IsolationLevel,
        NonceTracker, RuntimeKind,
    };

    fn sample_identity() -> HookArtifactIdentity<'static> {
        HookArtifactIdentity {
            fan: "u.tool.html_clean",
            io_spec: "abi:cbor-v1",
            base: "wasm32-unknown-unknown",
            fap: "ha:/e/rr/infra/hooks/html_clean",
            rrp: "t:/hace/engine/rr/infra/hooks/artifacts/html_clean.wasm",
        }
    }

    #[test]
    fn wasm_rejects_ffi_mode() {
        let contract = FanCallContract {
            identity: sample_identity(),
            runtime: RuntimeKind::Wasm,
            mode: ConnectMode::RacFfi,
            abi_id: Some("abi:cbor-v1"),
            ffi_symbol: Some("entry"),
            rac_endpoint: Some("rac://rr/hooks"),
        };
        assert!(contract.validate().is_err());
    }

    #[test]
    fn python_requires_rac_mode() {
        let contract = FanCallContract {
            identity: sample_identity(),
            runtime: RuntimeKind::Python,
            mode: ConnectMode::LocalAbi,
            abi_id: Some("abi:cbor-v1"),
            ffi_symbol: None,
            rac_endpoint: None,
        };
        assert!(contract.validate().is_err());
    }

    #[test]
    fn capability_blocks_unsafe_mode() {
        let contract = FanCallContract {
            identity: sample_identity(),
            runtime: RuntimeKind::Rust,
            mode: ConnectMode::LocalFfi,
            abi_id: None,
            ffi_symbol: Some("hook_entry"),
            rac_endpoint: None,
        };
        let cap = Capability {
            allowed_fans: &["u.tool.html_clean"],
            allowed_modes: &[ConnectMode::LocalFfi, ConnectMode::RacAbi],
            max_isolation: IsolationLevel::Medium,
        };
        assert!(contract.enforce_capability(&cap).is_err());
    }

    #[test]
    fn canonicalize_is_deterministic() {
        let mut calls = [
            FanCallEvent {
                contract: FanCallContract {
                    identity: HookArtifactIdentity {
                        fan: "u.tool.b",
                        ..sample_identity()
                    },
                    runtime: RuntimeKind::Rust,
                    mode: ConnectMode::RacAbi,
                    abi_id: Some("abi:cbor-v1"),
                    ffi_symbol: None,
                    rac_endpoint: Some("rac://rr/hooks"),
                },
                nonce: 2,
            },
            FanCallEvent {
                contract: FanCallContract {
                    identity: HookArtifactIdentity {
                        fan: "u.tool.a",
                        ..sample_identity()
                    },
                    runtime: RuntimeKind::Rust,
                    mode: ConnectMode::RacAbi,
                    abi_id: Some("abi:cbor-v1"),
                    ffi_symbol: None,
                    rac_endpoint: Some("rac://rr/hooks"),
                },
                nonce: 1,
            },
        ];
        canonicalize_calls(&mut calls);
        assert_eq!(calls[0].contract.identity.fan, "u.tool.a");
    }

    #[test]
    fn nonce_tracker_detects_replay() {
        let mut tracker = NonceTracker::new();
        assert!(tracker.check_and_insert(7).is_ok());
        assert!(tracker.check_and_insert(7).is_err());
    }
}
