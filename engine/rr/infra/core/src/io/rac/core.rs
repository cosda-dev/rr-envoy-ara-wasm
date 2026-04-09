//! RAC canonical envelope (RACI/RACIN/RACEX).

use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RacMode {
    Raci,
    Racin,
    Racex,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RacHeader {
    pub rac_id: [u8; 32],
    pub version: u16,
    pub mode: RacMode,
    pub timestamp_ms: u64,
    pub ttl_ms: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RacRoutingPeer {
    pub rna: [u8; 32],
    pub actor_id: [u8; 32],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RacRouting {
    pub src: RacRoutingPeer,
    pub dst: RacRoutingPeer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RacExecutionMode {
    Wasm,
    Native,
    Pass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RacIntent {
    pub action: [u8; 32],
    pub target: [u8; 32],
    pub execution_mode: RacExecutionMode,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RacContext {
    pub dim_snapshot: Vec<u8>,
    pub ruleset_hash: [u8; 32],
    pub rc_ref: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RacAuthority {
    pub ara_token: Vec<u8>,
    pub signature: Vec<u8>,
    pub trust_score: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RacResource {
    pub fuel_limit: u64,
    pub timeout_ms: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RacTrace {
    pub trace_id: [u8; 16],
    pub parent_id: [u8; 16],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RacEnvelope {
    pub header: RacHeader,
    pub routing: RacRouting,
    pub intent: RacIntent,
    pub payload: Vec<u8>,
    pub context: RacContext,
    pub authority: RacAuthority,
    pub resource: RacResource,
    pub trace: RacTrace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RacResultCode {
    Ok,
    Rejected,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RacResponse {
    pub code: RacResultCode,
    pub alr_blob: Vec<u8>,
}
