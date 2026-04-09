//! mesh/rac_router.rs â€” RAC-based routing for distributed execution.
//!
//! Maps DNA execution requests to transport channels.
//! Phase 1: IPO-pass (always local).
//! Phase 2: A2A / API / ABI / WS / RPC / Stream selection.

use crate::mesh::node_registry::{select_node, Node, NodeId};

/// Transport channel type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    Local,
    RacA2A,
    Api,
    Abi,
    Ws,
    Rpc,
    Stream,
}

/// Routing decision.
#[derive(Debug, Clone, Copy)]
pub struct RouteDecision {
    pub target: NodeId,
    pub transport: Transport,
}

/// Route a DNA execution request.
/// Phase 1: always Local.
pub fn route(dna_id: &str, actor_id: u64, hint_remote: bool) -> RouteDecision {
    if !hint_remote {
        return RouteDecision {
            target: NodeId::LOCAL,
            transport: Transport::Local,
        };
    }
    let node = select_node(dna_id, actor_id);
    if node.id == NodeId::LOCAL {
        RouteDecision {
            target: NodeId::LOCAL,
            transport: Transport::Local,
        }
    } else {
        RouteDecision {
            target: node.id,
            transport: Transport::RacA2A,
        }
        // Phase 2: select transport based on payload size + latency
    }
}
