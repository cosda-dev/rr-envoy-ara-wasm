use crate::lease::{LeaseError, LeaseGrant, StaticLeaseStore};
use crate::types::{
    AagaState, AuthorizedAction, ExecutionGuard, GlobalVerdict, GuardSet, KernelEvent,
    LocalVerdict, NkcCapabilities, NkcScale, ReactorBinding,
};

pub trait NkcCapabilityProfile {
    fn profile_slug(&self) -> &'static str;

    fn capabilities(&self) -> NkcCapabilities;

    fn verify_actor(&self, _event: &KernelEvent) -> LocalVerdict {
        LocalVerdict::Approve
    }

    fn verify_signature(&self, event: &KernelEvent) -> LocalVerdict {
        let caps = self.capabilities();
        if !caps.signature_verification || !event.signature.is_empty() {
            LocalVerdict::Approve
        } else {
            LocalVerdict::Reject
        }
    }

    fn check_right_matrix(&self, event: &KernelEvent) -> LocalVerdict;

    fn apply_execution_guards(
        &self,
        event: &KernelEvent,
        lease: &LeaseGrant,
    ) -> Result<GuardSet, AagaError>;

    fn reactor_binding(&self) -> ReactorBinding {
        ReactorBinding::Royda
    }

    fn authority_level(&self, lease: &LeaseGrant) -> u16 {
        lease.max_authority_level
    }

    fn initial_global_verdict(&self) -> Option<GlobalVerdict> {
        if self.capabilities().federated_consensus {
            Some(GlobalVerdict::Conflict)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AagaError {
    ActorRejected,
    SignatureRejected,
    MatrixRejected,
    Lease(LeaseError),
    GuardRejected,
    Deferred,
}

pub struct AagaGate<P> {
    profile: P,
    leases: StaticLeaseStore,
}

impl<P> AagaGate<P> {
    pub fn new(profile: P, leases: StaticLeaseStore) -> Self {
        Self { profile, leases }
    }

    pub fn profile(&self) -> &P {
        &self.profile
    }

    pub fn leases(&self) -> &StaticLeaseStore {
        &self.leases
    }
}

impl<P> AagaGate<P>
where
    P: NkcCapabilityProfile,
{
    pub fn admit(&self, event: KernelEvent) -> Result<AuthorizedAction, AagaError> {
        match self.profile.verify_actor(&event) {
            LocalVerdict::Approve => {}
            LocalVerdict::Reject => return Err(AagaError::ActorRejected),
            LocalVerdict::Defer => return Err(AagaError::Deferred),
        }

        match self.profile.verify_signature(&event) {
            LocalVerdict::Approve => {}
            LocalVerdict::Reject => return Err(AagaError::SignatureRejected),
            LocalVerdict::Defer => return Err(AagaError::Deferred),
        }

        match self.profile.check_right_matrix(&event) {
            LocalVerdict::Approve => {}
            LocalVerdict::Reject => return Err(AagaError::MatrixRejected),
            LocalVerdict::Defer => return Err(AagaError::Deferred),
        }

        let lease = self.leases.validate(&event).map_err(AagaError::Lease)?;

        let guards = self
            .profile
            .apply_execution_guards(&event, &lease)
            .map_err(|_| AagaError::GuardRejected)?;

        Ok(AuthorizedAction {
            action_id: event.event_id,
            actor_id: event.actor_id,
            intent_hash: event.intent_hash,
            lease_id: lease.lease_id,
            target_rfn: event.target_rfn,
            requested_right: lease.right_class,
            authority_level: self.profile.authority_level(&lease),
            capability_profile: self.profile.profile_slug(),
            reactor_binding: self.profile.reactor_binding(),
            guards_applied: guards,
            aaga_state: AagaState::Completed,
            local_verdict: LocalVerdict::Approve,
            global_verdict: self.profile.initial_global_verdict(),
            emitted_at: event.emitted_at,
        })
    }
}

pub fn guard_for_scale(scale: NkcScale, proof_required: bool) -> GuardSet {
    let guard = match scale {
        NkcScale::Nano => ExecutionGuard {
            timeout_micros: 50_000,
            memory_bytes: 512 * 1024,
            max_io_bytes: 4 * 1024,
            proof_required,
        },
        NkcScale::Micro => ExecutionGuard {
            timeout_micros: 100_000,
            memory_bytes: 2 * 1024 * 1024,
            max_io_bytes: 16 * 1024,
            proof_required,
        },
        NkcScale::Mini => ExecutionGuard {
            timeout_micros: 250_000,
            memory_bytes: 8 * 1024 * 1024,
            max_io_bytes: 64 * 1024,
            proof_required,
        },
        NkcScale::Mega => ExecutionGuard {
            timeout_micros: 500_000,
            memory_bytes: 64 * 1024 * 1024,
            max_io_bytes: 256 * 1024,
            proof_required,
        },
    };
    GuardSet::single(guard)
}
