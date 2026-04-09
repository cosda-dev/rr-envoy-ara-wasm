//! Minimal orchestrator: QIDE -> HKTE -> ACME.

extern crate alloc;

use alloc::vec::Vec;

use crate::core::{Bytes32, ProjectionStatus, SrbCommitEvent, Slot};
use crate::projection::unified::{AcmeEngine, HkteEngine, QideEngine, ProjectionHasher};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrchState {
    Idle,
    QidePhase,
    HktePhase,
    AcmePhase,
    Finalized,
    Error,
}

pub struct SrbOrchestrator<Q, H, A, P>
where
    Q: QideEngine,
    H: HkteEngine,
    A: AcmeEngine,
    P: ProjectionHasher,
{
    pub state: OrchState,
    pub qide: Q,
    pub hkte: H,
    pub acme: A,
    pub projection_history: Vec<(Bytes32, Slot)>,
    pub max_history_size: usize,
    pub _marker: core::marker::PhantomData<P>,
}

impl<Q, H, A, P> SrbOrchestrator<Q, H, A, P>
where
    Q: QideEngine,
    H: HkteEngine,
    A: AcmeEngine,
    P: ProjectionHasher,
{
    pub fn new(qide: Q, hkte: H, acme: A, max_history: usize) -> Self {
        Self {
            state: OrchState::Idle,
            qide,
            hkte,
            acme,
            projection_history: Vec::new(),
            max_history_size: max_history,
            _marker: core::marker::PhantomData,
        }
    }

    pub fn process(&mut self, event: &SrbCommitEvent) -> ProjectionStatus {
        let projection_id = Self::compute_projection_id::<P>(event);
        if self.is_projection_applied(&projection_id) {
            return ProjectionStatus::Skipped;
        }

        self.state = OrchState::QidePhase;
        let qide_result = self.qide.project_identity(event);
        if qide_result.status == ProjectionStatus::Conflict {
            self.state = OrchState::Error;
            return ProjectionStatus::Conflict;
        }
        if qide_result.status == ProjectionStatus::Error {
            self.state = OrchState::Error;
            return ProjectionStatus::Error;
        }

        self.state = OrchState::HktePhase;
        let hkte_result = self.hkte.project_knowledge(event);
        if hkte_result.status == ProjectionStatus::Conflict {
            let _ = self.qide.rollback_projection(&qide_result.projection_id);
            self.state = OrchState::Error;
            return ProjectionStatus::Conflict;
        }
        if hkte_result.status == ProjectionStatus::Error {
            let _ = self.qide.rollback_projection(&qide_result.projection_id);
            self.state = OrchState::Error;
            return ProjectionStatus::Error;
        }

        if event.receipt_ref.is_some() {
            self.state = OrchState::AcmePhase;
            let acme_result = self.acme.attach_receipt(event);
            if acme_result.status == ProjectionStatus::ReceiptInvalid {
                let _ = self.hkte.rollback_projection(&hkte_result.projection_id);
                let _ = self.qide.rollback_projection(&qide_result.projection_id);
                self.state = OrchState::Error;
                return ProjectionStatus::ReceiptInvalid;
            }
            if acme_result.status == ProjectionStatus::Error {
                let _ = self.hkte.rollback_projection(&hkte_result.projection_id);
                let _ = self.qide.rollback_projection(&qide_result.projection_id);
                self.state = OrchState::Error;
                return ProjectionStatus::Error;
            }
        }

        self.record_projection(projection_id, event.slot);
        self.state = OrchState::Finalized;
        ProjectionStatus::Applied
    }

    pub fn reset(&mut self) {
        self.state = OrchState::Idle;
    }

    pub fn history_size(&self) -> usize {
        self.projection_history.len()
    }

    fn compute_projection_id<Ph: ProjectionHasher>(event: &SrbCommitEvent) -> Bytes32 {
        let mut buf = Vec::new();
        buf.extend_from_slice(&event.commit_id);
        buf.extend_from_slice(&event.root_hash);
        buf.extend_from_slice(&event.slot.to_le_bytes());
        buf.extend_from_slice(&event.hlc.to_le_bytes());
        Ph::hash(&buf)
    }

    fn is_projection_applied(&self, projection_id: &Bytes32) -> bool {
        self.projection_history.iter().any(|(id, _)| id == projection_id)
    }

    fn record_projection(&mut self, projection_id: Bytes32, slot: Slot) {
        self.projection_history.push((projection_id, slot));
        while self.projection_history.len() > self.max_history_size {
            self.projection_history.remove(0);
        }
    }
}
