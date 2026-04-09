use crate::load::{AbiInfo, EngineDescriptor};

/// RAC policy modes (canonical taxonomy).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RacMode {
    Attested,
    Disabled,
    Local,
    PolicyStack,
    FederationMode,
}

/// RAC channels for IO infrastructure canon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RacChannel {
    /// RACI: in-process or same node instance transport.
    RaciInstance,
    /// RACIN: intranet ingress path.
    RacinIntranet,
    /// RACEX: extranet egress path.
    RacexExtranet,
    /// RAX: exchange fabric (network relay layer).
    RaxExchange,
}

/// Carrier bindings under RAC/RAX (transport-neutral intent framing).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RacCarrier {
    Abi,
    Ffi,
    Http,
    Ws,
    Quic,
    Grpc,
    Mcp,
    A2a,
}

/// Minimal deterministic envelope header used by IO-level RAC checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RacEnvelopeHeader {
    pub actor_id: u64,
    pub nonce: u128,
    pub epoch: u64,
    pub scope_bits: u8,
}

/// Canonical envelope (opaque payload at IO boundary).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RacEnvelope<'a> {
    pub header: RacEnvelopeHeader,
    pub rc_id: Option<&'a str>,
    pub ara_scope: Option<&'a str>,
    pub payload: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RacError {
    EmptyPayload,
    InvalidScope,
    MissingContract,
    MissingAraScope,
    ForbiddenChannel,
    ForbiddenCarrier,
    ForbiddenEnvelope,
}

/// API descriptor (Phase 1 skeleton).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApiDescriptor {
    pub name: &'static str,
    pub version: u16,
}

/// MCP descriptor (Phase 1 skeleton).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct McpDescriptor {
    pub name: &'static str,
    pub version: u16,
}

/// Bridge descriptor (Phase 1 skeleton).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BridgeDescriptor {
    pub name: &'static str,
    pub protocol: &'static str,
}

/// RAC policy interface.
pub trait RacPolicy {
    fn mode(&self) -> RacMode;

    fn allow_channel(&self, _channel: RacChannel) -> bool {
        true
    }

    fn allow_carrier(&self, _carrier: RacCarrier) -> bool {
        true
    }

    fn allow_envelope(&self, _env: &RacEnvelope<'_>) -> bool {
        true
    }

    fn allow_abi(&self, _desc: &EngineDescriptor, _abi: &AbiInfo) -> bool {
        true
    }

    fn allow_api(&self, _api: &ApiDescriptor) -> bool {
        true
    }

    fn allow_mcp(&self, _mcp: &McpDescriptor) -> bool {
        true
    }

    fn allow_bridge(&self, _bridge: &BridgeDescriptor) -> bool {
        true
    }
}

/// No-op policy (permits all).
pub struct NoopRacPolicy;

impl RacPolicy for NoopRacPolicy {
    fn mode(&self) -> RacMode {
        RacMode::Local
    }
}

/// Strict policy (skeleton) — denies when disabled.
pub struct StrictRacPolicy {
    pub mode: RacMode,
    pub allow_unsafe_ffi: bool,
    pub allow_extranet: bool,
}

impl RacPolicy for StrictRacPolicy {
    fn mode(&self) -> RacMode {
        self.mode
    }

    fn allow_channel(&self, channel: RacChannel) -> bool {
        if matches!(self.mode, RacMode::Disabled) {
            return false;
        }
        if matches!(channel, RacChannel::RacexExtranet) && !self.allow_extranet {
            return false;
        }
        true
    }

    fn allow_carrier(&self, carrier: RacCarrier) -> bool {
        if matches!(self.mode, RacMode::Disabled) {
            return false;
        }
        if matches!(carrier, RacCarrier::Ffi) && !self.allow_unsafe_ffi {
            return false;
        }
        true
    }

    fn allow_envelope(&self, env: &RacEnvelope<'_>) -> bool {
        if matches!(self.mode, RacMode::Disabled) {
            return false;
        }
        env.scope_bits() != 0 && !env.payload.is_empty()
    }

    fn allow_abi(&self, _desc: &EngineDescriptor, _abi: &AbiInfo) -> bool {
        !matches!(self.mode, RacMode::Disabled)
    }

    fn allow_api(&self, _api: &ApiDescriptor) -> bool {
        !matches!(self.mode, RacMode::Disabled)
    }

    fn allow_mcp(&self, _mcp: &McpDescriptor) -> bool {
        !matches!(self.mode, RacMode::Disabled)
    }

    fn allow_bridge(&self, _bridge: &BridgeDescriptor) -> bool {
        !matches!(self.mode, RacMode::Disabled)
    }
}

impl<'a> RacEnvelope<'a> {
    pub fn scope_bits(&self) -> u8 {
        self.header.scope_bits
    }
}

/// Canonical channel mapping from high-level RAC mode.
pub const fn mode_channel(mode: RacMode) -> RacChannel {
    match mode {
        RacMode::Local => RacChannel::RaciInstance,
        RacMode::Attested | RacMode::PolicyStack => RacChannel::RacinIntranet,
        RacMode::FederationMode => RacChannel::RaxExchange,
        RacMode::Disabled => RacChannel::RaciInstance,
    }
}

/// Deterministic RAC gate for IO admission.
pub fn enforce_rac_call(
    policy: &dyn RacPolicy,
    channel: RacChannel,
    carrier: RacCarrier,
    env: &RacEnvelope<'_>,
) -> Result<(), RacError> {
    if env.payload.is_empty() {
        return Err(RacError::EmptyPayload);
    }
    if env.scope_bits() == 0 {
        return Err(RacError::InvalidScope);
    }
    if !policy.allow_channel(channel) {
        return Err(RacError::ForbiddenChannel);
    }
    // RAX channel is economic/contract boundary: require RC + ARA binding.
    if matches!(channel, RacChannel::RaxExchange) {
        if env.rc_id.is_none() {
            return Err(RacError::MissingContract);
        }
        if env.ara_scope.is_none() {
            return Err(RacError::MissingAraScope);
        }
    }
    if !policy.allow_carrier(carrier) {
        return Err(RacError::ForbiddenCarrier);
    }
    if !policy.allow_envelope(env) {
        return Err(RacError::ForbiddenEnvelope);
    }
    Ok(())
}

/// Stable hash for RAC call lineage (IO-level deterministic trace key).
pub fn rac_call_fingerprint(
    channel: RacChannel,
    carrier: RacCarrier,
    env: &RacEnvelope<'_>,
) -> [u8; 32] {
    // Small no_std deterministic hash (FNV lanes).
    const FNV_OFFSET: u64 = 0xcbf29ce484222325;
    const FNV_PRIME: u64 = 0x100000001b3;

    fn mix(seed: u64, input: &[u8]) -> u64 {
        let mut state = seed;
        for &b in input {
            state ^= u64::from(b);
            state = state.wrapping_mul(FNV_PRIME);
        }
        state
    }

    let mut lanes = [FNV_OFFSET; 4];
    lanes[0] = mix(lanes[0], &[channel as u8, carrier as u8, env.header.scope_bits]);
    lanes[1] = mix(lanes[1], &env.header.actor_id.to_le_bytes());
    lanes[2] = mix(lanes[2], &env.header.nonce.to_le_bytes());
    lanes[3] = mix(lanes[3], &env.header.epoch.to_le_bytes());
    lanes[0] = mix(lanes[0], env.payload);
    if let Some(rc) = env.rc_id {
        lanes[1] = mix(lanes[1], rc.as_bytes());
    }
    if let Some(ara) = env.ara_scope {
        lanes[2] = mix(lanes[2], ara.as_bytes());
    }

    let mut out = [0u8; 32];
    for (i, lane) in lanes.iter().enumerate() {
        out[i * 8..(i + 1) * 8].copy_from_slice(&lane.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_mode_maps_to_raci() {
        assert_eq!(mode_channel(RacMode::Local), RacChannel::RaciInstance);
    }

    #[test]
    fn strict_policy_blocks_ffi_when_not_allowed() {
        let policy = StrictRacPolicy {
            mode: RacMode::Attested,
            allow_unsafe_ffi: false,
            allow_extranet: false,
        };
        let env = RacEnvelope {
            header: RacEnvelopeHeader {
                actor_id: 7,
                nonce: 9,
                epoch: 1,
                scope_bits: 0b0010,
            },
            rc_id: None,
            ara_scope: None,
            payload: b"abc",
        };
        let result = enforce_rac_call(&policy, RacChannel::RacinIntranet, RacCarrier::Ffi, &env);
        assert_eq!(result, Err(RacError::ForbiddenCarrier));
    }

    #[test]
    fn fingerprint_is_deterministic() {
        let env = RacEnvelope {
            header: RacEnvelopeHeader {
                actor_id: 42,
                nonce: 88,
                epoch: 5,
                scope_bits: 0b0010,
            },
            rc_id: Some("rc://exchange/bid.v1"),
            ara_scope: Some("ara://scope/exchange"),
            payload: b"payload",
        };
        let a = rac_call_fingerprint(RacChannel::RacinIntranet, RacCarrier::Abi, &env);
        let b = rac_call_fingerprint(RacChannel::RacinIntranet, RacCarrier::Abi, &env);
        assert_eq!(a, b);
    }

    #[test]
    fn rax_requires_contract_and_ara() {
        let policy = StrictRacPolicy {
            mode: RacMode::FederationMode,
            allow_unsafe_ffi: false,
            allow_extranet: true,
        };
        let env = RacEnvelope {
            header: RacEnvelopeHeader {
                actor_id: 99,
                nonce: 101,
                epoch: 3,
                scope_bits: 0b0010,
            },
            rc_id: None,
            ara_scope: None,
            payload: b"exchange",
        };
        let result = enforce_rac_call(&policy, RacChannel::RaxExchange, RacCarrier::Abi, &env);
        assert_eq!(result, Err(RacError::MissingContract));
    }
}
