//! mesh/node_registry.rs â€” Node registry for distributed execution.
//!
//! Phase 1: static array of known nodes, simple heuristic selection.
//! Phase 2: dynamic registry via RAC discovery, latency-aware routing.

/// Node identity + routing metadata.
#[derive(Debug, Clone, Copy)]
pub struct Node {
    pub id: NodeId,
    pub authority_score: u16, // higher = more privileged
    pub latency_ms: u16,      // estimated latency
    pub alive: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub u64);

impl NodeId {
    pub const LOCAL: Self = Self(0);
}

/// Static node registry (Phase 1).
const NODES: &[Node] = &[
    Node {
        id: NodeId(0),
        authority_score: 100,
        latency_ms: 0,
        alive: true,
    }, // local
    Node {
        id: NodeId(1),
        authority_score: 80,
        latency_ms: 5,
        alive: false,
    }, // stub remote A
    Node {
        id: NodeId(2),
        authority_score: 60,
        latency_ms: 10,
        alive: false,
    }, // stub remote B
];

/// Select best node for execution.
/// Heuristic: alive + highest authority_score + lowest latency.
pub fn select_best() -> &'static Node {
    let mut best = &NODES[0];
    for n in NODES {
        if !n.alive {
            continue;
        }
        if n.authority_score > best.authority_score
            || (n.authority_score == best.authority_score && n.latency_ms < best.latency_ms)
        {
            best = n;
        }
    }
    best
}

/// Select node for given DNA + actor_id (Phase 1: always local).
pub fn select_node(_dna_id: &str, _actor_id: u64) -> &'static Node {
    &NODES[0] // Phase 2: affinity routing
}
