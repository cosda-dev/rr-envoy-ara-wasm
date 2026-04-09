use alloc::collections::VecDeque;
use alloc::vec::Vec;

use crate::aaga::{AagaError, AagaGate, NkcCapabilityProfile};
use crate::types::{AagaState, AuthorizedAction, KernelEvent, LocalVerdict};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventLoopStats {
    pub queued: usize,
    pub processed: u64,
    pub approved: u64,
    pub rejected: u64,
    pub deferred: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdmissionRecord {
    pub event_id: u64,
    pub verdict: LocalVerdict,
    pub final_state: AagaState,
    pub action: Option<AuthorizedAction>,
    pub error: Option<AagaError>,
}

pub struct NkcEventLoop<P> {
    queue: VecDeque<KernelEvent>,
    gate: AagaGate<P>,
    stats: EventLoopStats,
}

impl<P> NkcEventLoop<P>
where
    P: NkcCapabilityProfile,
{
    pub fn new(gate: AagaGate<P>) -> Self {
        Self {
            queue: VecDeque::new(),
            gate,
            stats: EventLoopStats::default(),
        }
    }

    pub fn submit(&mut self, event: KernelEvent) {
        self.queue.push_back(event);
        self.stats.queued = self.queue.len();
    }

    pub fn submit_batch<I>(&mut self, events: I)
    where
        I: IntoIterator<Item = KernelEvent>,
    {
        for event in events {
            self.submit(event);
        }
    }

    pub fn process_next(&mut self) -> Option<AdmissionRecord> {
        let event = self.queue.pop_front()?;
        self.stats.queued = self.queue.len();
        self.stats.processed = self.stats.processed.saturating_add(1);

        let event_id = event.event_id;
        let record = match self.gate.admit(event) {
            Ok(action) => {
                self.stats.approved = self.stats.approved.saturating_add(1);
                AdmissionRecord {
                    event_id,
                    verdict: LocalVerdict::Approve,
                    final_state: AagaState::Completed,
                    action: Some(action),
                    error: None,
                }
            }
            Err(error) => {
                let (verdict, state) = match error {
                    AagaError::Deferred => {
                        self.stats.deferred = self.stats.deferred.saturating_add(1);
                        (LocalVerdict::Defer, AagaState::Deferred)
                    }
                    _ => {
                        self.stats.rejected = self.stats.rejected.saturating_add(1);
                        (LocalVerdict::Reject, AagaState::Rejected)
                    }
                };

                AdmissionRecord {
                    event_id,
                    verdict,
                    final_state: state,
                    action: None,
                    error: Some(error),
                }
            }
        };

        Some(record)
    }

    pub fn drain(&mut self, limit: usize) -> Vec<AdmissionRecord> {
        let mut out = Vec::new();
        for _ in 0..limit {
            let Some(record) = self.process_next() else {
                break;
            };
            out.push(record);
        }
        out
    }

    pub fn stats(&self) -> &EventLoopStats {
        &self.stats
    }

    pub fn gate(&self) -> &AagaGate<P> {
        &self.gate
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::String;
    use alloc::vec;

    use crate::aaga::{guard_for_scale, AagaGate, NkcCapabilityProfile};
    use crate::lease::{LeaseGrant, LeaseScope, StaticLeaseStore};
    use crate::types::{KernelEvent, LocalVerdict, NkcCapabilities, NkcScale, RightClass};

    use super::NkcEventLoop;

    struct TestProfile;

    impl NkcCapabilityProfile for TestProfile {
        fn profile_slug(&self) -> &'static str {
            "test"
        }

        fn capabilities(&self) -> NkcCapabilities {
            NkcCapabilities {
                scale: NkcScale::Nano,
                static_rules: true,
                signature_verification: false,
                rc_binding: false,
                asc_voting: false,
                federated_consensus: false,
                ze_proof: false,
            }
        }

        fn check_right_matrix(&self, _event: &KernelEvent) -> LocalVerdict {
            LocalVerdict::Approve
        }

        fn apply_execution_guards(
            &self,
            _event: &KernelEvent,
            _lease: &LeaseGrant,
        ) -> Result<crate::types::GuardSet, crate::aaga::AagaError> {
            Ok(guard_for_scale(NkcScale::Nano, false))
        }
    }

    #[test]
    fn event_loop_approves_valid_event() {
        let lease = LeaseGrant {
            lease_id: 7,
            actor_id: [1; 32],
            right_class: RightClass::Execute,
            scope: LeaseScope::Prefix(String::from("rr.")),
            issued_at: 0,
            expires_at: 100,
            max_energy: 1000,
            max_authority_level: 2,
        };
        let gate = AagaGate::new(TestProfile, StaticLeaseStore::new(vec![lease]));
        let mut loop_ = NkcEventLoop::new(gate);
        loop_.submit(KernelEvent {
            event_id: 9,
            actor_id: [1; 32],
            intent_hash: [2; 32],
            target_rfn: String::from("rr.kernel.demo"),
            requested_right: RightClass::Execute,
            authority_token: vec![],
            signature: vec![],
            lease_id: 7,
            emitted_at: 1,
            requested_energy: 128,
            asc_weight: 0,
        });

        let record = loop_.process_next().expect("record");
        assert_eq!(record.verdict, LocalVerdict::Approve);
        assert!(record.action.is_some());
    }
}
