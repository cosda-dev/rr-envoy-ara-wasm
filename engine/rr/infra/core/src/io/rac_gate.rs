//! io/rac_gate.rs — RAC Gate protocol (auth + rate + isolation).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RacOrigin {
    Internal,
    External,
    Bridge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RacHeader {
    pub request_id: [u8; 16],
    pub actor_id: [u8; 32],
    pub node_id: [u8; 32],
    pub timestamp_ms: u64,
    pub nonce: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RacContext {
    pub intent_hash: [u8; 32],
    pub authority_level: u8,
    pub asc_weight: u32,
    pub gate_id: [u8; 16],
    pub origin: RacOrigin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RacPayload<'a> {
    pub method: &'a str,
    pub args_hash: [u8; 32],
    pub body: &'a [u8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RacSignature {
    pub alue_sig: [u8; 64],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RacEnvelope<'a> {
    pub header: RacHeader,
    pub context: RacContext,
    pub payload: RacPayload<'a>,
    pub signature: RacSignature,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RacResultCode {
    Ok,
    NotFound,
    Error,
    Rejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RacResponse<'a> {
    pub result: RacResultCode,
    pub body: &'a [u8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RacGateError {
    AuthFailed,
    AscRejected,
    RateLimited,
    IsolationBlocked,
    InvalidEnvelope,
    InternalError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RacGateStage {
    Auth,
    Rate,
    Isolation,
    Dispatch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RacGateEvent {
    pub request_id: [u8; 16],
    pub actor_id: [u8; 32],
    pub stage: RacGateStage,
    pub result: RacResultCode,
}

pub trait RacAuth {
    fn verify(&self, env: &RacEnvelope) -> Result<(), RacGateError>;
}

pub trait RacRate {
    fn check(&self, actor_id: [u8; 32], weight: u32) -> Result<(), RacGateError>;
}

pub trait RacIsolation {
    fn allow(&self, env: &RacEnvelope) -> Result<(), RacGateError>;
}

pub trait RacDispatcher {
    fn dispatch<'a>(&self, env: &RacEnvelope<'a>) -> Result<RacResponse<'a>, RacGateError>;
}

pub trait RacAuditSink {
    fn emit(&self, event: RacGateEvent);
}

pub trait RacGate {
    fn handle<'a>(&self, env: &RacEnvelope<'a>) -> Result<RacResponse<'a>, RacGateError>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct NoopAudit;

impl RacAuditSink for NoopAudit {
    fn emit(&self, _event: RacGateEvent) {}
}

pub struct RacGateEngine<A, R, I, D, U>
where
    A: RacAuth,
    R: RacRate,
    I: RacIsolation,
    D: RacDispatcher,
    U: RacAuditSink,
{
    pub auth: A,
    pub rate: R,
    pub isolation: I,
    pub dispatch: D,
    pub audit: U,
}

impl<A, R, I, D, U> RacGateEngine<A, R, I, D, U>
where
    A: RacAuth,
    R: RacRate,
    I: RacIsolation,
    D: RacDispatcher,
    U: RacAuditSink,
{
    pub fn new(auth: A, rate: R, isolation: I, dispatch: D, audit: U) -> Self {
        Self {
            auth,
            rate,
            isolation,
            dispatch,
            audit,
        }
    }

    fn emit_stage(&self, env: &RacEnvelope<'_>, stage: RacGateStage, result: RacResultCode) {
        self.audit.emit(RacGateEvent {
            request_id: env.header.request_id,
            actor_id: env.header.actor_id,
            stage,
            result,
        });
    }
}

impl<A, R, I, D, U> RacGate for RacGateEngine<A, R, I, D, U>
where
    A: RacAuth,
    R: RacRate,
    I: RacIsolation,
    D: RacDispatcher,
    U: RacAuditSink,
{
    fn handle<'a>(&self, env: &RacEnvelope<'a>) -> Result<RacResponse<'a>, RacGateError> {
        if let Err(err) = self.auth.verify(env) {
            self.emit_stage(env, RacGateStage::Auth, RacResultCode::Rejected);
            return Err(err);
        }
        self.emit_stage(env, RacGateStage::Auth, RacResultCode::Ok);

        if let Err(err) = self.rate.check(env.header.actor_id, env.context.asc_weight) {
            self.emit_stage(env, RacGateStage::Rate, RacResultCode::Rejected);
            return Err(err);
        }
        self.emit_stage(env, RacGateStage::Rate, RacResultCode::Ok);

        if let Err(err) = self.isolation.allow(env) {
            self.emit_stage(env, RacGateStage::Isolation, RacResultCode::Rejected);
            return Err(err);
        }
        self.emit_stage(env, RacGateStage::Isolation, RacResultCode::Ok);

        let resp = self.dispatch.dispatch(env)?;
        let result = if resp.result == RacResultCode::Ok {
            RacResultCode::Ok
        } else {
            RacResultCode::Error
        };
        self.emit_stage(env, RacGateStage::Dispatch, result);
        Ok(resp)
    }
}
