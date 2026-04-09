use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::types::{Hash32, KernelEvent, RightClass};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeaseScope {
    Any,
    ExactTarget(String),
    Prefix(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaseGrant {
    pub lease_id: u64,
    pub actor_id: Hash32,
    pub right_class: RightClass,
    pub scope: LeaseScope,
    pub issued_at: u64,
    pub expires_at: u64,
    pub max_energy: u32,
    pub max_authority_level: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeaseError {
    MissingLease,
    Expired,
    ActorMismatch,
    ScopeMismatch,
    RightMismatch,
    BudgetExceeded,
}

#[derive(Clone, Debug, Default)]
pub struct StaticLeaseStore {
    grants: BTreeMap<u64, LeaseGrant>,
}

impl StaticLeaseStore {
    pub fn new(grants: Vec<LeaseGrant>) -> Self {
        let mut map = BTreeMap::new();
        for grant in grants {
            map.insert(grant.lease_id, grant);
        }
        Self { grants: map }
    }

    pub fn insert(&mut self, grant: LeaseGrant) {
        self.grants.insert(grant.lease_id, grant);
    }

    pub fn get(&self, lease_id: u64) -> Option<&LeaseGrant> {
        self.grants.get(&lease_id)
    }

    pub fn validate(&self, event: &KernelEvent) -> Result<LeaseGrant, LeaseError> {
        let Some(grant) = self.grants.get(&event.lease_id) else {
            return Err(LeaseError::MissingLease);
        };

        if grant.actor_id != event.actor_id {
            return Err(LeaseError::ActorMismatch);
        }

        if grant.right_class != event.requested_right {
            return Err(LeaseError::RightMismatch);
        }

        if event.emitted_at > grant.expires_at {
            return Err(LeaseError::Expired);
        }

        if event.requested_energy > grant.max_energy {
            return Err(LeaseError::BudgetExceeded);
        }

        if !grant.scope.matches(&event.target_rfn) {
            return Err(LeaseError::ScopeMismatch);
        }

        Ok(grant.clone())
    }
}

impl LeaseScope {
    pub fn matches(&self, target_rfn: &str) -> bool {
        match self {
            LeaseScope::Any => true,
            LeaseScope::ExactTarget(expected) => expected == target_rfn,
            LeaseScope::Prefix(prefix) => target_rfn.starts_with(prefix),
        }
    }
}
