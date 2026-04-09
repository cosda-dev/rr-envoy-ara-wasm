use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use super::types::{ActorId, TrustEdge, TrustNode};

pub struct TrustGraph {
    pub nodes: BTreeMap<ActorId, TrustNode>,
    pub edges: Vec<TrustEdge>,
}

impl TrustGraph {
    pub fn new() -> Self {
        Self {
            nodes: BTreeMap::new(),
            edges: Vec::new(),
        }
    }

    pub fn add_node(&mut self, actor_id: ActorId) {
        self.nodes.insert(actor_id.clone(), TrustNode { actor_id });
    }

    pub fn add_edge(&mut self, edge: TrustEdge) {
        self.edges.push(edge);
    }

    /// Sum incoming trust (deterministic under stable input ordering).
    pub fn incoming_trust(&self, actor_id: &str) -> f32 {
        self.edges
            .iter()
            .filter(|e| e.to == actor_id)
            .map(|e| e.weight)
            .fold(0.0, |acc, w| acc + w)
    }
}
