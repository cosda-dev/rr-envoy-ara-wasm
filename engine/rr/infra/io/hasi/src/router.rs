//! router.rs — HasiRouter (Kernel Dispatcher)
//!
//! HASI Router = kernel dispatcher, NOT HTTP router.
//!
//! ## Canonical pipeline (hasi-runtime-router-spec.v1)
//!
//! ```text
//! RacEnvelope bytes
//!     │
//!     ▼ [1] decode → RouterContext + PipelinePacket
//!     ▼ [2] AceGate    (token/context checks)          → evidence: "ACE"
//!     ▼ [3] HkcsGate   (scope/energy checks)           → evidence: "HKCS"
//!     ▼ [4] RfnResolver → packet.route = Some(RfnRoute)
//!     ▼ [5] ACL/Authority check (route-bound validation)
//!     ▼ [6] Dispatcher  → Executor trait → ExecResult
//!     └── (RouterContext + evidence chain → ALR)
//! ```
//!
//! ## Executor bridge
//! Dispatcher selects executor by route.strategy:
//!   DirectAtom      → &'static dyn Executor (NativeFnExecutor OR hacetime)
//!   IpoPass         → ExecResult::Passed
//!   TeleportOut     → ExecResult::Teleported
//!   RecursiveEngine → ExecResult::Passed (ME pending)
//!
//! ## CAEM descriptors
//! - IPO:  Input=RacEnvelope | Process=pipeline | Output=(ExecResult, RouterContext)
//! - PEG:  Port=RAC.A2A/ABI  | Execute=NKC.ARE  | Gate=ASTC/L1Hace
//! - RFN:  ha:/e/rr/infra/rfn/io/mod/hasi/router
//! - FAP:  ha:/e/rr/infra/io/hasi


use rr_infra_dna::AuthorityLevel;

use crate::{
    ace::{AceError, AceGate},
    context::{AuthorityScope, RouterContext},
    dispatch::{Dispatcher, ExecResult},
    hkcs::{HkcsError, HkcsGate},
    ipo::{IpoGate, PipelineError, PipelinePacket},
    rfn_resolver::{ExecutionStrategy, RfnResolver, RfnRoute},
};

// ── RAC envelope layout (minimum v1) ──────────────────────────────────────────
//
// Offset | Size | Field
// -------|------|---------------------------------------------
//   0    |  4   | magic: [0xAA, 0x51, 0x52, 0x41]  (HASI-RAC placeholder)
//   4    |  8   | actor_id: u64 LE
//  12    | 16   | nonce: u128 LE
//  28    |  1   | authority_level: u8
//  29    |  8   | remaining_energy: u64 LE
//  37    |  1   | scope_bits: u8  (RB=0, RAC=1, MOMENT=2, TUBE=3)
//  38    |  8   | epoch: u64 LE
//  46    |  *   | payload (variable)
//
// Minimum envelope: 46 bytes (empty payload)

const HASI_RAC_MAGIC: [u8; 4] = [0xAA, 0x51, 0x52, 0x41];
const MIN_ENVELOPE_LEN: usize = 46;

// ── HasiRouter ────────────────────────────────────────────────────────────────

/// HasiRouter — HASI kernel dispatcher.
///
/// Owns all pipeline stages. Stateless between calls (no interior mutability).
///
/// Usage:
/// ```rust,no_run
/// use rr_infra_io_hasi::router::HasiRouter;
///
/// let mut router = HasiRouter::new();
/// // Register routes in router.resolver.table
/// // Register executors in router.dispatch
/// let envelope_bytes = &[0u8; 46];
/// let result = router.handle(envelope_bytes);
/// ```
pub struct HasiRouter {
    pub ace: AceGate,
    pub hkcs: HkcsGate,
    pub resolver: RfnResolver,
    pub dispatch: Dispatcher,
}

impl HasiRouter {
    pub const fn new() -> Self {
        Self {
            ace: AceGate::new(),
            hkcs: HkcsGate::new(),
            resolver: RfnResolver::new(),
            dispatch: Dispatcher::new(),
        }
    }

    /// Handle a raw RAC envelope.
    ///
    /// Returns `(ExecResult, RouterContext)` on success.
    /// RouterContext carries the full evidence chain for ALR emission.
    pub fn handle<'a>(
        &self,
        envelope: &'a [u8],
    ) -> Result<(ExecResult, RouterContext), PipelineError> {
        // Stage 1: Decode
        let (packet, mut ctx) = self.decode(envelope)?;

        // Stage 2: ACE
        let packet = self
            .ace
            .process(packet)
            .map_err(|err| PipelineError::Rejected {
                gate: "ACE",
                code: ace_error_code(err),
            })?;
        ctx.record_gate(self.ace.gate_label(), true);

        // Stage 3: HKCS
        let packet = self
            .hkcs
            .process(packet)
            .map_err(|err| PipelineError::Rejected {
                gate: "HKCS",
                code: hkcs_error_code(err),
            })?;
        ctx.record_gate(self.hkcs.gate_label(), true);

        // Stage 4: RFN Resolver
        let packet = self.resolver.resolve(packet);
        ctx.record_gate("RFN", packet.route.is_some());

        // Stage 5: ACL / authority checks bound to resolved route.
        authorize_route(&packet).map_err(|code| PipelineError::Rejected { gate: "ACL", code })?;
        ctx.record_gate("ACL", true);

        // Stage 6: Dispatch → Executor
        let result = self.dispatch.dispatch(packet)?;
        let ok = matches!(
            result,
            ExecResult::Ok { .. } | ExecResult::Passed | ExecResult::Teleported { .. }
        );
        ctx.record_gate("DISPATCH", ok);

        Ok((result, ctx))
    }

    /// Route-only pipeline (no dispatch).
    ///
    /// Runs: decode → ACE → HKCS → RFN → ACL, then returns the packet + context.
    /// Use this to insert HACETO + RSME between routing and execution.
    pub fn route_only<'a>(
        &self,
        envelope: &'a [u8],
    ) -> Result<(PipelinePacket<'a>, RouterContext), (PipelineError, RouterContext)> {
        // Stage 1: Decode
        let (packet, mut ctx) = match self.decode(envelope) {
            Ok(v) => v,
            Err(err) => {
                let ctx =
                    RouterContext::from_packet(0, 0, AuthorityLevel::L5Viber, [0u8; 32], 0, 0, 0);
                return Err((err, ctx));
            }
        };

        // Stage 2: ACE
        let packet = match self.ace.process(packet) {
            Ok(p) => {
                ctx.record_gate(self.ace.gate_label(), true);
                p
            }
            Err(err) => {
                ctx.record_gate(self.ace.gate_label(), false);
                return Err((
                    PipelineError::Rejected {
                        gate: "ACE",
                        code: ace_error_code(err),
                    },
                    ctx,
                ));
            }
        };

        // Stage 3: HKCS
        let packet = match self.hkcs.process(packet) {
            Ok(p) => {
                ctx.record_gate(self.hkcs.gate_label(), true);
                p
            }
            Err(err) => {
                ctx.record_gate(self.hkcs.gate_label(), false);
                return Err((
                    PipelineError::Rejected {
                        gate: "HKCS",
                        code: hkcs_error_code(err),
                    },
                    ctx,
                ));
            }
        };

        // Stage 4: RFN Resolver
        let packet = self.resolver.resolve(packet);
        ctx.record_gate("RFN", packet.route.is_some());

        // Stage 5: ACL / authority checks bound to resolved route.
        if let Err(code) = authorize_route(&packet) {
            ctx.record_gate("ACL", false);
            return Err((PipelineError::Rejected { gate: "ACL", code }, ctx));
        }
        ctx.record_gate("ACL", true);

        Ok((packet, ctx))
    }

    // ── Decode RAC envelope ──────────────────────────────────────────────────

    fn decode<'a>(
        &self,
        envelope: &'a [u8],
    ) -> Result<(PipelinePacket<'a>, RouterContext), PipelineError> {
        if envelope.len() < MIN_ENVELOPE_LEN {
            return Err(PipelineError::Malformed);
        }
        if envelope[..4] != HASI_RAC_MAGIC {
            return Err(PipelineError::Malformed);
        }

        // actor_id: bytes 4..12
        let actor_id = u64::from_le_bytes(envelope[4..12].try_into().unwrap_or([0u8; 8]));

        // nonce: bytes 12..28
        let nonce = u128::from_le_bytes(envelope[12..28].try_into().unwrap_or([0u8; 16]));

        // authority_level: byte 28
        let authority_level =
            AuthorityLevel::from_u8(envelope[28]).ok_or(PipelineError::Malformed)?;

        // remaining_energy: bytes 29..37
        let remaining_energy = u64::from_le_bytes(envelope[29..37].try_into().unwrap_or([0u8; 8]));

        // scope_bits: byte 37
        let scope_bits = envelope[37];

        // epoch: bytes 38..46
        let epoch = u64::from_le_bytes(envelope[38..46].try_into().unwrap_or([0u8; 8]));

        // Payload starts at offset 46
        let raw = &envelope[46..];

        let packet = PipelinePacket {
            raw,
            route: None,
            actor_level: authority_level,
            actor_id,
            nonce,
            scope_bits,
            remaining_energy,
            epoch,
        };

        let dim_hash = derive_dim_snapshot(
            actor_id,
            nonce,
            authority_level,
            scope_bits,
            remaining_energy,
            epoch,
            raw,
        );
        let ctx = RouterContext::from_packet(
            actor_id,
            scope_bits,
            authority_level,
            dim_hash,
            remaining_energy,
            nonce,
            epoch,
        );

        Ok((packet, ctx))
    }
}

fn derive_dim_snapshot(
    actor_id: u64,
    nonce: u128,
    authority_level: AuthorityLevel,
    scope_bits: u8,
    remaining_energy: u64,
    epoch: u64,
    payload: &[u8],
) -> [u8; 32] {
    let mut hash = [0u8; 32];
    mix64(&mut hash, 0, actor_id);
    mix128(&mut hash, 8, nonce);
    hash[24] ^= authority_level as u8;
    hash[25] ^= scope_bits;
    mix64(&mut hash, 16, remaining_energy);
    mix64(&mut hash, 0, epoch);

    for (idx, byte) in payload.iter().enumerate() {
        let lane = idx & 31;
        hash[lane] = hash[lane]
            .wrapping_add(*byte)
            .rotate_left(((idx as u32) & 0x07) + 1);
        hash[(lane + 13) & 31] ^= byte.wrapping_add((idx as u8).rotate_left(1));
    }

    hash
}

#[inline]
fn mix64(out: &mut [u8; 32], offset: usize, value: u64) {
    let bytes = value.to_le_bytes();
    for (i, b) in bytes.iter().enumerate() {
        out[(offset + i) & 31] ^= *b;
    }
}

#[inline]
fn mix128(out: &mut [u8; 32], offset: usize, value: u128) {
    let bytes = value.to_le_bytes();
    for (i, b) in bytes.iter().enumerate() {
        out[(offset + i) & 31] ^= *b;
    }
}

fn ace_error_code(err: AceError) -> u8 {
    match err {
        AceError::MissingActor => 0x11,
        AceError::MissingNonce => 0x12,
        AceError::InvalidEpoch => 0x13,
    }
}

fn hkcs_error_code(err: HkcsError) -> u8 {
    match err {
        HkcsError::MissingScope => 0x21,
        HkcsError::InvalidScopeBits => 0x22,
        HkcsError::InsufficientEnergy => 0x23,
        HkcsError::SurfaceScopeViolation => 0x24,
    }
}

fn authorize_route(packet: &PipelinePacket<'_>) -> Result<(), u8> {
    let route = packet.route.ok_or(0x31)?;
    if !is_valid_canon_me(route.canon_me) {
        return Err(0x32);
    }
    if route.module.is_empty() || route.feature.is_empty() {
        return Err(0x33);
    }
    if route.module.as_bytes().contains(&b'*') || route.feature.as_bytes().contains(&b'*') {
        return Err(0x34);
    }
    // IPO pass is an acknowledge-only path: validate namespace, then allow.
    if route.strategy == ExecutionStrategy::IpoPass {
        return Ok(());
    }
    if packet.raw.is_empty() && route.strategy != ExecutionStrategy::IpoPass {
        return Err(0x35);
    }

    let min_energy = minimum_energy_for_strategy(route.strategy);
    if packet.remaining_energy < min_energy {
        return Err(0x36);
    }

    let required_scope = required_scope_for_route(&route);
    if packet.scope_bits & required_scope == 0 {
        return Err(0x37);
    }

    // Consumer surface cannot execute direct/recursive/teleport at this layer.
    if packet.actor_level == AuthorityLevel::L5Viber && route.strategy != ExecutionStrategy::IpoPass
    {
        return Err(0x38);
    }

    // Sensitive MEs require at least partner-level authority.
    if is_sensitive_me(route.canon_me) && packet.actor_level > AuthorityLevel::L3Partner {
        return Err(0x39);
    }

    Ok(())
}

fn minimum_energy_for_strategy(strategy: ExecutionStrategy) -> u64 {
    match strategy {
        ExecutionStrategy::IpoPass => 1,
        ExecutionStrategy::TeleportOut => 8,
        ExecutionStrategy::DirectAtom => 16,
        ExecutionStrategy::RecursiveEngine => 24,
    }
}

fn required_scope_for_route(route: &RfnRoute) -> u8 {
    match route.canon_me {
        [b'i', b'o'] | [b'c', 0] => AuthorityScope::TUBE,
        [b'k', 0] | [b'e', 0] => AuthorityScope::MOMENT,
        [b's', 0] | [b'r', 0] => AuthorityScope::RB,
        _ => AuthorityScope::RAC,
    }
}

fn is_sensitive_me(canon_me: [u8; 2]) -> bool {
    matches!(
        canon_me,
        [b'a', 0] | [b'a', b's'] | [b'i', 0] | [b'k', 0] | [b'r', b'c'] | [b'r', 0]
    )
}

fn is_valid_canon_me(canon_me: [u8; 2]) -> bool {
    match canon_me {
        [b'a', b's'] | [b'i', b'o'] | [b'r', b'c'] => true,
        [letter, 0] => matches!(
            letter,
            b'a' | b'c'
                | b'd'
                | b'e'
                | b'f'
                | b'g'
                | b'h'
                | b'i'
                | b'j'
                | b'k'
                | b'l'
                | b'm'
                | b'n'
                | b'o'
                | b'p'
                | b'q'
                | b'r'
                | b's'
                | b'u'
                | b'v'
        ),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::vec::Vec;

    use super::{HasiRouter, MIN_ENVELOPE_LEN};
    use crate::ipo::PipelineError;
    use crate::rfn_resolver::{ExecutionStrategy, RfnRoute};
    use rr_infra_dna::AuthorityLevel;

    fn envelope(
        actor_id: u64,
        nonce: u128,
        level: AuthorityLevel,
        energy: u64,
        scope_bits: u8,
        epoch: u64,
        payload: &[u8],
    ) -> Vec<u8> {
        let mut out = Vec::with_capacity(MIN_ENVELOPE_LEN + payload.len());
        out.extend_from_slice(&[0xAA, 0x51, 0x52, 0x41]);
        out.extend_from_slice(&actor_id.to_le_bytes());
        out.extend_from_slice(&nonce.to_le_bytes());
        out.push(level as u8);
        out.extend_from_slice(&energy.to_le_bytes());
        out.push(scope_bits);
        out.extend_from_slice(&epoch.to_le_bytes());
        out.extend_from_slice(payload);
        out
    }

    #[test]
    fn rejects_invalid_scope_bits() {
        let router = HasiRouter::new();
        let env = envelope(7, 9, AuthorityLevel::L3Partner, 100, 0b1_0000, 1, b"ok");
        match router.handle(&env) {
            Err(PipelineError::Rejected {
                gate: "HKCS",
                code: 0x22,
            }) => {}
            other => panic!("unexpected result: {:?}", other.is_ok()),
        }
    }

    #[test]
    fn rejects_l5_direct_execution() {
        let mut router = HasiRouter::new();
        let actor_id = 11u64;
        let nonce = 5u128;
        let qpid = actor_id ^ (nonce as u64);
        router.resolver.table.register(
            qpid,
            RfnRoute::me1(b'p', "mod", "run", ExecutionStrategy::DirectAtom),
        );

        let env = envelope(
            actor_id,
            nonce,
            AuthorityLevel::L5Viber,
            100,
            crate::context::AuthorityScope::RAC,
            1,
            b"exec",
        );
        match router.handle(&env) {
            Err(PipelineError::Rejected {
                gate: "ACL",
                code: 0x38,
            }) => {}
            other => panic!("unexpected result: {:?}", other.is_ok()),
        }
    }

    #[test]
    fn accepts_valid_ipo_pass_path() {
        let mut router = HasiRouter::new();
        let actor_id = 21u64;
        let nonce = 13u128;
        let qpid = actor_id ^ (nonce as u64);
        router.resolver.table.register(
            qpid,
            RfnRoute::io("pass", "ipo_pass", ExecutionStrategy::IpoPass),
        );

        let env = envelope(
            actor_id,
            nonce,
            AuthorityLevel::L5Viber,
            10,
            crate::context::AuthorityScope::RAC,
            1,
            b"noop",
        );
        let (result, ctx) = router.handle(&env).unwrap();
        assert!(matches!(result, crate::dispatch::ExecResult::Passed));
        assert!(ctx
            .evidence
            .entries()
            .iter()
            .any(|e| e.gate_label == "ACL" && e.passed));
    }
}