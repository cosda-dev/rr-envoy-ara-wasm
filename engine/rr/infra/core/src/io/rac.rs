//! io/rac.rs — RAC module root (protocol + dispatch bridge).

use crate::cka::adapter::{CkaError, CkaRequest, CkaResponse};

pub mod core;
pub mod gateway;
pub mod racex;
pub mod raci;
pub mod racin;
pub mod signer;
pub mod validator;

pub use core::{
    RacAuthority, RacContext, RacEnvelope, RacHeader, RacIntent, RacMode, RacResource,
    RacResponse, RacRouting, RacRoutingPeer, RacTrace,
};
pub use gateway::{RacGateway, RacGatewayHandler};
pub use signer::RacSigner;
pub use validator::{RacValidationError, RacValidator};

/// Remote dispatch via RAC transport.
/// Phase 1: IPO-pass (stub returns local fallback).
/// Phase 2: serialize → RAC envelope → send to target node → decode ALR.
pub fn dispatch_remote<I, O, F>(req: CkaRequest<I>, execute_fn: F) -> CkaResponse<O>
where
    I: AsRef<[u8]>,
    O: AsRef<[u8]>,
    F: FnOnce() -> Result<O, ()>,
{
    // Phase 2.5: remote transport is not wired yet, but routing is no longer
    // hard-failed. We select target and execute locally when target is local.
    // Remote node id path is preserved for future transport integration.
    let target = select_node(req.astc.actor_id, req.dna_id);
    if target.is_local() {
        return run_local(req, execute_fn);
    }

    // Remote path placeholder until RAC fabric lands.
    CkaResponse::Err(CkaError::RoutingFailed)
}

/// Node selection (Phase 1: always local).
pub fn select_node(actor_id: u64, dna_id: &str) -> NodeId {
    let _ = (actor_id, dna_id);
    NodeId(0) // local node
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeId(pub u64);

impl NodeId {
    #[inline]
    pub const fn is_local(self) -> bool {
        self.0 == 0
    }
}

fn run_local<I, O, F>(req: CkaRequest<I>, execute_fn: F) -> CkaResponse<O>
where
    I: AsRef<[u8]>,
    O: AsRef<[u8]>,
    F: FnOnce() -> Result<O, ()>,
{
    match execute_fn() {
        Ok(output) => CkaResponse::Ok {
            output,
            trace_id: local_trace(req.payload.as_ref(), req.astc.actor_id),
        },
        Err(_) => CkaResponse::Err(CkaError::RoutingFailed),
    }
}

#[inline]
fn local_trace(payload: &[u8], actor_id: u64) -> u64 {
    let mut trace = actor_id.rotate_left(13) ^ 0xA1A1_5EED_3618_0001u64;
    for (idx, byte) in payload.iter().enumerate() {
        trace ^= (*byte as u64) << ((idx & 7) * 8);
        trace = trace.rotate_left(5).wrapping_mul(0x9E37_79B1_7F4A_7C15);
    }
    trace
}
