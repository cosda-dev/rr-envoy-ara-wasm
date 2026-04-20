//! Comet HARIA - Hyper Authority Route Integration Actor.
//!
//! Canon: HARIA is the execution gate. HURI is the routing logic inside HARIA.

#![forbid(unsafe_code)]

pub mod authority;
pub mod caem;
pub mod canon;
pub mod causality_tracker;
pub mod context;
pub mod dim_engine;
pub mod error;
pub mod exec;
pub mod execution;
pub mod frame_codec;
pub mod frame_ring_buffer;
pub mod identity;
pub mod ingest;
pub mod interop;
#[cfg(feature = "hariatime-bridge")]
pub mod hariatime_bridge;
#[cfg(feature = "quic-transport")]
pub mod haria_quic_transport;
pub mod multi_node_coordinator;
pub mod pipeline;
pub mod proof;
pub mod qide;
pub mod rac;
pub mod rac_stream;
pub mod rac_router;
pub mod rc_binder;
pub mod routing;
pub mod stream;
pub mod stream_scheduler;
pub mod transport;

pub use canon::{
    CANON_SCOPE as HARIA_CANON_SCOPE,
    ROUTER_ROLE as HARIA_ROUTER_ROLE,
};

use authority::AuthorityGate;
use causality_tracker::CausalityTracker;
use comet_scheduler::{Scheduler, Task};
use comet_x_hok::{HokContext, HokHook};
use context::DimBuilder;
use dim_engine::DimEngine;
use error::{HariaError, HariaResult};
use exec::universal_router::{
    adjust_weight_for_runtime, runtime_hint_from_payload, strip_runtime_prefix, UniversalRouter,
};
use execution::{Alr, RcEntry, RcExecutor};
use identity::{Identity, IdentityResolver};
use ingest::Intent;
use pipeline::fast_path::{is_fast_path_eligible, FastPathPipeline};
use proof::ProofEngine;
use qide::QideResolver;
use rac_router::{Qpid, RacRequest, RacRouter};
use rac_stream::{handle_frame as handle_stream_frame, RacStreamFrame, StreamError, StreamSession};
#[cfg(feature = "hariatime-bridge")]
use rac_stream::handle_frame_with_engine;
use rc_binder::RcBinder;
use routing::{AuthorityState, HuriRouter, RouteContext, RouteDecision};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use transport::{HariaPacket, Transport};

pub struct Haria {
    pub identity: Box<dyn IdentityResolver>,
    pub context: Box<dyn DimBuilder>,
    pub authority: Option<Box<dyn AuthorityGate>>,
    pub executor: Box<dyn RcExecutor>,
    pub scheduler: Option<Arc<dyn Scheduler<RcEntry>>>,
    pub rac_router: Option<Box<dyn RacRouter>>,
    pub universal_router: Option<Arc<UniversalRouter>>,
    pub router: Box<dyn HuriRouter>,
    pub transport: Box<dyn Transport>,
    pub proof: Box<dyn ProofEngine>,
    pub qide: Box<dyn QideResolver>,
    pub dim_engine: Box<dyn DimEngine>,
    pub rc_binder: Box<dyn RcBinder>,
    pub causality_tracker: Box<dyn CausalityTracker>,
    pub hok: Option<Box<dyn HokHook>>,
}

impl Haria {
    pub fn handle_intent(&self, intent: Intent) -> HariaResult<Alr> {
        let identity = self.identity.resolve(&intent)?;
        if is_fast_path_eligible(&identity, &intent) {
            let pipeline = FastPathPipeline::new(
                self.executor.as_ref(),
                self.proof.as_ref(),
                self.router.as_ref(),
                self.transport.as_ref(),
                self.scheduler.as_deref(),
                self.rac_router.as_deref(),
                self.universal_router.as_deref(),
                self.dim_engine.as_ref(),
                self.rc_binder.as_ref(),
                self.causality_tracker.as_ref(),
                self.hok.as_deref(),
            );
            return pipeline.run(intent, identity.qide, identity.authority.asc_weight_hint);
        }

        self.handle_intent_full(identity, intent)
    }

    pub fn handle_quick_packet(&self, packet: &ingest::QuickPacket) -> HariaResult<RouteDecision> {
        let target = self.qide.resolve_hash(&packet.header.tgt_qide);
        let authority = AuthorityState::from_flags(packet.header.flags);
        let ctx = RouteContext {
            header: &packet.header,
            target,
            authority,
        };
        self.router.route(&ctx)
    }

    fn handle_intent_full(&self, identity: Identity, intent: Intent) -> HariaResult<Alr> {
        let dim = self.context.build(&identity, &intent)?;
        let dim_context = self.dim_engine.build_context(&dim, &identity, &intent);

        let protocol = intent.protocol.clone();
        let source = intent.source.clone();
        let runtime_hint = runtime_hint_from_payload(&intent.payload);

        let mut weight = identity.authority.asc_weight_hint;
        if let Some(gate) = self.authority.as_ref() {
            let decision = gate.authorize(&identity, &intent, &dim)?;
            if !decision.allow {
                return Err(HariaError::AuthorityDenied);
            }
            weight = decision.score;
        }
        weight = adjust_weight_for_runtime(weight, runtime_hint);
        let payload = intent.payload;
        let mut entry = RcEntry {
            dim: dim.clone(),
            input: payload,
        };
        if let Some(scheduler) = self.scheduler.as_ref() {
            let now = now_ns();
            scheduler.submit(Task::new(entry.clone(), weight, now));
            if let Some(task) = scheduler.pop(now_ns()) {
                entry = task.payload;
            }
        }
        let mut alr = if matches!(protocol, ingest::Protocol::Rac) {
            if let Some(router) = self.rac_router.as_ref() {
                let request_id = derive_request_id(&source, &entry.input);
                let rc_binding = self.rc_binder.bind(request_id, &entry.input);
                if !self.rc_binder.verify_pre_bind(&rc_binding) {
                    return Err(HariaError::ValidationFailed);
                }
                let causality = self.causality_tracker.next(request_id, &entry.input);
                if !self.causality_tracker.verify(&causality) {
                    return Err(HariaError::ValidationFailed);
                }
                if let Some(hok) = self.hok.as_deref() {
                    let mut hok_ctx = build_hok_context(
                        &identity.qide,
                        asc_weight_to_u32(weight),
                        "rac.route",
                        entry.input.len(),
                        source.as_str(),
                        Some(entry.dim.hash.to_vec()),
                    );
                    hok.pre_check(&mut hok_ctx)
                        .map_err(|_| HariaError::AuthorityDenied)?;
                }
                let req = RacRequest {
                    request_id,
                    timestamp_ms: now_ms(),
                    qpid: Qpid::new(source),
                    asc_weight: asc_weight_to_u32(weight),
                    payload: entry.input,
                    astc: Some(entry.dim.hash.to_vec()),
                    dim: dim_context,
                    rc: rc_binding,
                    causality,
                };
                let resp = router.route(req).map_err(|_| HariaError::Execution)?;
                Alr {
                    status: if resp.status == 0 {
                        execution::AlrStatus::Accepted
                    } else {
                        execution::AlrStatus::Rejected
                    },
                    output: resp.data,
                    proof: Vec::new(),
                }
            } else if let Some(router) = self.universal_router.as_ref() {
                let (runtime, payload) = strip_runtime_prefix(&entry.input);
                let resp = router
                    .dispatch(runtime, payload, weight)
                    .map_err(|_| HariaError::Execution)?;
                Alr {
                    status: if resp.status == 0 {
                        execution::AlrStatus::Accepted
                    } else {
                        execution::AlrStatus::Rejected
                    },
                    output: resp.data,
                    proof: Vec::new(),
                }
            } else {
                self.executor.execute(entry)?
            }
        } else if let Some(router) = self.universal_router.as_ref() {
            let (runtime, payload) = strip_runtime_prefix(&entry.input);
            if runtime != exec::universal_router::RuntimeType::Unknown {
                let resp = router
                    .dispatch(runtime, payload, weight)
                    .map_err(|_| HariaError::Execution)?;
                Alr {
                    status: if resp.status == 0 {
                        execution::AlrStatus::Accepted
                    } else {
                        execution::AlrStatus::Rejected
                    },
                    output: resp.data,
                    proof: Vec::new(),
                }
            } else {
                self.executor.execute(entry)?
            }
        } else {
            self.executor.execute(entry)?
        };

        let proof = self.proof.generate(&alr)?;
        alr.proof = proof;

        let packet: HariaPacket = self.router.build_packet(&alr)?;
        self.transport.send(packet)?;

        Ok(alr)
    }

    /// Handle RAC streaming frame in trustless mode (Merkle + incremental reducer).
    pub fn handle_rac_stream(
        &self,
        session: &mut StreamSession,
        frame: RacStreamFrame,
    ) -> Result<[u8; 32], StreamError> {
        handle_stream_frame(session, frame)?;
        Ok(session.final_alr_root())
    }

    /// Decode frame packet bytes (canonical frame codec) and execute stream handler.
    pub fn handle_rac_stream_packet(
        &self,
        session: &mut StreamSession,
        frame_bytes: &[u8],
    ) -> Result<[u8; 32], StreamError> {
        let frame = crate::frame_codec::decode_owned(frame_bytes)
            .map_err(|_| StreamError::PayloadTampered)?;
        self.handle_rac_stream(session, frame)
    }

    /// Feature-gated E2E stream execution:
    /// frame -> hacetime preflight -> rr-wasm-runtime pool -> reducer -> ALR root.
    #[cfg(feature = "hariatime-bridge")]
    pub fn handle_rac_stream_with_hariatime(
        &self,
        session: &mut StreamSession,
        frame: RacStreamFrame,
        bridge: &mut crate::hariatime_bridge::HariaTimeStreamBridge,
    ) -> Result<[u8; 32], StreamError> {
        handle_frame_with_engine(session, frame, bridge)?;
        Ok(session.final_alr_root())
    }

    #[cfg(feature = "hariatime-bridge")]
    pub fn handle_rac_stream_packet_with_hariatime(
        &self,
        session: &mut StreamSession,
        frame_bytes: &[u8],
        bridge: &mut crate::hariatime_bridge::HariaTimeStreamBridge,
    ) -> Result<[u8; 32], StreamError> {
        let frame = crate::frame_codec::decode_owned(frame_bytes)
            .map_err(|_| StreamError::PayloadTampered)?;
        self.handle_rac_stream_with_hariatime(session, frame, bridge)
    }
}

fn now_ns() -> u64 {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let nanos = dur.as_nanos();
    if nanos > u64::MAX as u128 {
        u64::MAX
    } else {
        nanos as u64
    }
}

fn now_ms() -> u64 {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let millis = dur.as_millis();
    if millis > u64::MAX as u128 {
        u64::MAX
    } else {
        millis as u64
    }
}

fn asc_weight_to_u32(score: f32) -> u32 {
    let clamped = score.clamp(0.0, 1.0);
    (clamped * 1000.0) as u32
}

fn derive_request_id(source: &str, payload: &[u8]) -> [u8; 16] {
    let src = source.as_bytes();
    let mut out = [0u8; 16];
    for (idx, slot) in out.iter_mut().enumerate() {
        let s = src.get(idx % src.len().max(1)).copied().unwrap_or(0);
        let p = payload
            .get(idx % payload.len().max(1))
            .copied()
            .unwrap_or(0);
        *slot = s ^ p ^ ((idx as u8).wrapping_mul(17));
    }
    out
}

fn build_hok_context(
    actor_id: &[u8; 32],
    asc_weight: u32,
    method: &str,
    payload_size: usize,
    destination: &str,
    astc: Option<Vec<u8>>,
) -> HokContext {
    let astc_aligned = astc
        .as_ref()
        .map(|bytes| !bytes.is_empty())
        .unwrap_or(false);
    HokContext {
        actor_id: *actor_id,
        asc_weight,
        authority_score: None,
        method: method.to_string(),
        payload_size,
        destination: destination.to_string(),
        astc,
        astc_aligned,
        session_id: None,
        tool_name: None,
        model_id: None,
        user_intent: None,
    }
}
