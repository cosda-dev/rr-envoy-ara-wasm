//! hkcs.rs — HKCS Gate (Host Kernel Capability Stack)
//!
//! STATUS: minimal capability gate (phase-1 hardening).
//!
//! Responsibility (when real impl ships):
//!   - Validate caller declared `authority_scope` covers target feature
//!   - Check `remaining_energy` is sufficient for dispatch
//!   - Enforce capability matrix: AuthorityLevel × RfnRoute × scope bits
//!
//! Current behaviour:
//!   - Validates scope bitfield is present and canonical
//!   - Checks remaining energy floor
//!   - Restricts L5 surface callers to RAC-only scope
//!   - Forwards packet unchanged on success
//!
//! TODO: replace with full capability matrix when `rr-infra-kernel/capability` ships.


use rr_infra_dna::AuthorityLevel;

use crate::context::AuthorityScope;
use crate::ipo::{IpoGate, PipelinePacket};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HkcsError {
    MissingScope,
    InvalidScopeBits,
    InsufficientEnergy,
    SurfaceScopeViolation,
}

/// HKCS Gate — Host Kernel Capability Stack interface.
pub struct HkcsGate {
    min_energy: u64,
}

impl HkcsGate {
    pub const fn new() -> Self {
        Self { min_energy: 1 }
    }

    pub const fn with_min_energy(min_energy: u64) -> Self {
        Self { min_energy }
    }
}

impl<'a> IpoGate<'a> for HkcsGate {
    type GateError = HkcsError;

    fn process(&self, packet: PipelinePacket<'a>) -> Result<PipelinePacket<'a>, Self::GateError> {
        const VALID_SCOPE_MASK: u8 = AuthorityScope::RB
            | AuthorityScope::RAC
            | AuthorityScope::MOMENT
            | AuthorityScope::TUBE;

        if packet.scope_bits == 0 {
            return Err(HkcsError::MissingScope);
        }
        if packet.scope_bits & !VALID_SCOPE_MASK != 0 {
            return Err(HkcsError::InvalidScopeBits);
        }
        if packet.remaining_energy < self.min_energy {
            return Err(HkcsError::InsufficientEnergy);
        }

        // L5 surface callers are restricted to RAC-only scope at this layer.
        if packet.actor_level == AuthorityLevel::L5Viber && packet.scope_bits != AuthorityScope::RAC
        {
            return Err(HkcsError::SurfaceScopeViolation);
        }

        Ok(packet)
    }

    fn gate_label(&self) -> &'static str {
        "HKCS"
    }
}