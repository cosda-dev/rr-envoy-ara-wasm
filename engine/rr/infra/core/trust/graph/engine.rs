use super::{decay, propagation, TrustGraph, TrustNode};
use crate::time::ClockSnapshot;

pub struct TrustEngine {
    pub graph: TrustGraph,
}

impl TrustEngine {
    pub fn effective_weight(&self, actor_id: &str, now: ClockSnapshot) -> f32 {
        let node: &TrustNode = match self.graph.nodes.get(actor_id) {
            Some(n) => n,
            None => return 0.0,
        };

        let propagated = propagation::propagate(&self.graph, actor_id);
        let decayed = decay::decay(node.reputation_score, node.last_update_secs, now);

        (node.base_weight as f32) * (decayed + propagated)
    }

    /// ASC integration helper: compute dynamic weight for ASC output.
    pub fn asc_weight(&self, actor_id: &str, now: ClockSnapshot) -> f32 {
        self.effective_weight(actor_id, now)
    }
}
