use rr_infra_dna::{
    validate_ime_claim, AuthorityLevel, ImeCode, ImeExecutionClaim, ImeSpec, SealCeiling,
};

use crate::error::ImeError;
use crate::hash::feh32;
use crate::registry::{ImeRegistry, ImeTarget};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImeExecutionIntent<'a> {
    pub ime_code: &'a str,
    pub actor_id: &'a str,
    pub rfn: &'a str,
    pub caller_level: AuthorityLevel,
    pub requested_level: AuthorityLevel,
    pub requested_seal: SealCeiling,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImeResolution {
    pub ime: ImeSpec,
    pub target: ImeTarget,
    pub feh: [u8; 32],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImeCapability<'a> {
    pub allowed_actor: &'a str,
    pub rfn_prefix: &'a str,
}

/// IME planner with AGME-constrained gate.
pub struct ImePlanner {
    registry: ImeRegistry,
}

impl ImePlanner {
    pub fn new(registry: ImeRegistry) -> Self {
        Self { registry }
    }

    pub fn with_defaults() -> Self {
        Self::new(ImeRegistry::with_defaults())
    }

    pub fn resolve(&self, intent: &ImeExecutionIntent<'_>) -> Result<ImeResolution, ImeError> {
        let ime = ImeCode::from_str(intent.ime_code).ok_or(ImeError::UnknownIme)?;
        let claim = ImeExecutionClaim {
            ime,
            caller_level: intent.caller_level,
            requested_level: intent.requested_level,
            requested_seal: intent.requested_seal,
        };

        let spec = validate_ime_claim(claim).map_err(ImeError::Agme)?;
        let target = self.registry.resolve(ime).ok_or(ImeError::TargetNotFound)?;

        let feh = feh32(&[
            intent.ime_code.as_bytes(),
            intent.actor_id.as_bytes(),
            intent.rfn.as_bytes(),
            spec.io_interface_prefix.as_bytes(),
        ]);

        Ok(ImeResolution {
            ime: spec,
            target,
            feh,
        })
    }

    /// Same IME resolve flow with additional ARA-like capability gate.
    pub fn resolve_authorized(
        &self,
        intent: &ImeExecutionIntent<'_>,
        capability: &ImeCapability<'_>,
    ) -> Result<ImeResolution, ImeError> {
        if intent.actor_id != capability.allowed_actor {
            return Err(ImeError::UnauthorizedActor);
        }
        if !intent.rfn.starts_with(capability.rfn_prefix) {
            return Err(ImeError::UnauthorizedRfn);
        }
        self.resolve(intent)
    }
}

impl Default for ImePlanner {
    fn default() -> Self {
        Self::with_defaults()
    }
}

#[cfg(test)]
mod tests {
    use rr_infra_dna::{AgmeImeViolation, AuthorityLevel, SealCeiling};

    use super::{ImeCapability, ImeError, ImeExecutionIntent, ImePlanner};

    #[test]
    fn planner_resolves_when_claim_is_valid() {
        let planner = ImePlanner::with_defaults();
        let intent = ImeExecutionIntent {
            ime_code: "io",
            actor_id: "actor-01",
            rfn: "io.exec.dispatch",
            caller_level: AuthorityLevel::L1Hace,
            requested_level: AuthorityLevel::L1Hace,
            requested_seal: SealCeiling::Core,
        };
        let output = planner.resolve(&intent).unwrap();
        assert_eq!(output.target.slot_id, 217);
    }

    #[test]
    fn planner_rejects_authority_escalation() {
        let planner = ImePlanner::with_defaults();
        let intent = ImeExecutionIntent {
            ime_code: "u",
            actor_id: "actor-02",
            rfn: "u.tool.seal",
            caller_level: AuthorityLevel::L3Partner,
            requested_level: AuthorityLevel::L1Hace,
            requested_seal: SealCeiling::Mod,
        };
        let output = planner.resolve(&intent);
        assert_eq!(
            output,
            Err(ImeError::Agme(AgmeImeViolation::AuthorityMonotonicity))
        );
    }

    #[test]
    fn planner_rejects_seal_ceiling_overflow() {
        let planner = ImePlanner::with_defaults();
        let intent = ImeExecutionIntent {
            ime_code: "e",
            actor_id: "actor-03",
            rfn: "e.bid.submit",
            caller_level: AuthorityLevel::L3Partner,
            requested_level: AuthorityLevel::L3Partner,
            requested_seal: SealCeiling::Core,
        };
        let output = planner.resolve(&intent);
        assert_eq!(
            output,
            Err(ImeError::Agme(AgmeImeViolation::SealCeilingExceeded))
        );
    }

    #[test]
    fn planner_rejects_unauthorized_actor() {
        let planner = ImePlanner::with_defaults();
        let intent = ImeExecutionIntent {
            ime_code: "io",
            actor_id: "actor-88",
            rfn: "io.exec.dispatch",
            caller_level: AuthorityLevel::L1Hace,
            requested_level: AuthorityLevel::L1Hace,
            requested_seal: SealCeiling::Core,
        };
        let cap = ImeCapability {
            allowed_actor: "actor-01",
            rfn_prefix: "io.",
        };
        let output = planner.resolve_authorized(&intent, &cap);
        assert_eq!(output, Err(ImeError::UnauthorizedActor));
    }

    #[test]
    fn planner_rejects_unauthorized_rfn() {
        let planner = ImePlanner::with_defaults();
        let intent = ImeExecutionIntent {
            ime_code: "io",
            actor_id: "actor-01",
            rfn: "k.sec.auth",
            caller_level: AuthorityLevel::L1Hace,
            requested_level: AuthorityLevel::L1Hace,
            requested_seal: SealCeiling::Core,
        };
        let cap = ImeCapability {
            allowed_actor: "actor-01",
            rfn_prefix: "io.",
        };
        let output = planner.resolve_authorized(&intent, &cap);
        assert_eq!(output, Err(ImeError::UnauthorizedRfn));
    }
}
