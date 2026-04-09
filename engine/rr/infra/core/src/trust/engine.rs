use alloc::collections::BTreeMap;

use super::clock::ClockSnapshot;
use super::graph::TrustGraph;
use super::reputation::Reputation;
use super::types::{ActorId, TrustEdge};

pub struct TrustEngine {
    pub graph: TrustGraph,
    pub reputations: BTreeMap<ActorId, Reputation>,
}

impl TrustEngine {
    pub fn new() -> Self {
        Self {
            graph: TrustGraph::new(),
            reputations: BTreeMap::new(),
        }
    }

    pub fn register_actor(&mut self, actor_id: ActorId, base_weight: f32, now: u64) {
        self.graph.add_node(actor_id.clone());
        self.reputations.insert(
            actor_id.clone(),
            Reputation::new(actor_id, base_weight, now),
        );
    }

    pub fn add_trust(&mut self, from: ActorId, to: ActorId, weight: f32, now: u64) {
        self.graph.add_edge(TrustEdge {
            from,
            to,
            weight,
            last_update: now,
        });
    }

    pub fn record_success(&mut self, actor_id: &str, now: u64) {
        if let Some(rep) = self.reputations.get_mut(actor_id) {
            rep.record_success(now);
        }
    }

    pub fn record_failure(&mut self, actor_id: &str, now: u64) {
        if let Some(rep) = self.reputations.get_mut(actor_id) {
            rep.record_failure(now);
        }
    }

    pub fn record_activity(&mut self, actor_id: &str, now: u64) {
        if let Some(rep) = self.reputations.get_mut(actor_id) {
            rep.record_activity(now);
        }
    }

    /// Deterministic ASC weight (no governance logic).
    pub fn asc_weight(&self, actor_id: &str, clock: &ClockSnapshot) -> f32 {
        let rep = match self.reputations.get(actor_id) {
            Some(r) => r,
            None => return 0.0,
        };

        let trust = self.graph.incoming_trust(actor_id);
        let perf = rep.performance();
        let decay = rep.decay(clock.epoch_secs);

        rep.base_weight * perf * (1.0 + trust) * rep.activity_score * decay
    }
}
