//! ace.rs — ACE Gate (Authority Constitution Engine)
//!
//! STATUS: minimal constitutional gate (phase-1 hardening).
//!
//! Responsibility (when real impl ships):
//!   - Validate caller's RC contract binding matches target RFN
//!   - Enforce constitutional rules (rc_frame_id → rule execution)
//!   - Reject if ASTC profile insufficient for target authority
//!
//! Current behaviour:
//!   - Rejects missing actor_id
//!   - Rejects missing nonce
//!   - Rejects invalid epoch (epoch < min_epoch)
//!   - Forwards packet unchanged on success
//!
//! TODO: replace with full RC-frame + ASTC contract evaluation when `rr-infra-ace` ships.


use crate::ipo::{IpoGate, PipelinePacket};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AceError {
    MissingActor,
    MissingNonce,
    InvalidEpoch,
}

/// ACE Gate — Authority Constitution Engine interface.
pub struct AceGate {
    min_epoch: u64,
}

impl AceGate {
    pub const fn new() -> Self {
        Self { min_epoch: 1 }
    }

    pub const fn with_min_epoch(min_epoch: u64) -> Self {
        Self { min_epoch }
    }
}

impl<'a> IpoGate<'a> for AceGate {
    type GateError = AceError;

    fn process(&self, packet: PipelinePacket<'a>) -> Result<PipelinePacket<'a>, Self::GateError> {
        if packet.actor_id == 0 {
            return Err(AceError::MissingActor);
        }
        if packet.nonce == 0 {
            return Err(AceError::MissingNonce);
        }
        if packet.epoch < self.min_epoch {
            return Err(AceError::InvalidEpoch);
        }
        Ok(packet)
    }

    fn gate_label(&self) -> &'static str {
        "ACE"
    }
}