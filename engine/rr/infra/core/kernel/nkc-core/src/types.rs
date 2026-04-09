use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

pub type Hash32 = [u8; 32];
pub type Bytes = Vec<u8>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NkcScale {
    Nano,
    Micro,
    Mini,
    Mega,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RightClass {
    Read,
    Write,
    Execute,
    Govern,
    Federate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReactorBinding {
    LocalOnly,
    Royda,
    Are,
    Federated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalVerdict {
    Approve,
    Reject,
    Defer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlobalVerdict {
    FinalApprove,
    FinalReject,
    Conflict,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AagaState {
    Received,
    MatrixChecked,
    LeaseBound,
    ExecGuarded,
    Mutating,
    Completed,
    Rejected,
    Deferred,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NkcCapabilities {
    pub scale: NkcScale,
    pub static_rules: bool,
    pub signature_verification: bool,
    pub rc_binding: bool,
    pub asc_voting: bool,
    pub federated_consensus: bool,
    pub ze_proof: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KernelEvent {
    pub event_id: u64,
    pub actor_id: Hash32,
    pub intent_hash: Hash32,
    pub target_rfn: String,
    pub requested_right: RightClass,
    pub authority_token: Bytes,
    pub signature: Bytes,
    pub lease_id: u64,
    pub emitted_at: u64,
    pub requested_energy: u32,
    pub asc_weight: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExecutionGuard {
    pub timeout_micros: u64,
    pub memory_bytes: u64,
    pub max_io_bytes: u32,
    pub proof_required: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuardSet {
    pub guards: Vec<ExecutionGuard>,
}

impl GuardSet {
    pub fn single(guard: ExecutionGuard) -> Self {
        Self { guards: vec![guard] }
    }

    pub fn proof_required(&self) -> bool {
        self.guards.iter().any(|guard| guard.proof_required)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorizedAction {
    pub action_id: u64,
    pub actor_id: Hash32,
    pub intent_hash: Hash32,
    pub lease_id: u64,
    pub target_rfn: String,
    pub requested_right: RightClass,
    pub authority_level: u16,
    pub capability_profile: &'static str,
    pub reactor_binding: ReactorBinding,
    pub guards_applied: GuardSet,
    pub aaga_state: AagaState,
    pub local_verdict: LocalVerdict,
    pub global_verdict: Option<GlobalVerdict>,
    pub emitted_at: u64,
}
