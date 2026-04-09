//! mesh/caem_graph.rs â€” CAEM multi-APE execution graph.
//!
//! Models APE execution as a DAG (Directed Acyclic Graph).
//! Phase 1: sequential execution of nodes in declaration order.
//! Phase 2: topological sort + parallel scheduling by ASTC priority.

/// Single APE node in the CAEM execution graph.
#[derive(Debug, Clone, Copy)]
pub struct CaemNode {
    pub node_id: u64,
    pub dna_id: &'static str,
    pub engine_id: u64,
    /// Dependencies: indices of nodes that must complete before this one.
    pub deps: &'static [usize],
    /// ASTC authority level required.
    pub min_level: u8,
}

/// Directed edge (output of `from` feeds input of `to`).
#[derive(Debug, Clone, Copy)]
pub struct CaemEdge {
    pub from: usize,
    pub to: usize,
}

/// CAEM execution graph.
pub struct CaemGraph {
    pub nodes: &'static [CaemNode],
    pub edges: &'static [CaemEdge],
}

/// Result of one node execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeResult {
    Ok,
    Failed,
    Skipped,
}

/// Execute graph sequentially (Phase 1).
/// Calls `execute_fn(node)` for each node in order.
/// Skips nodes whose dependencies failed.
pub fn execute_sequential<F>(graph: &CaemGraph, execute_fn: &mut F) -> [NodeResult; 16]
where
    F: FnMut(&CaemNode) -> NodeResult,
{
    let mut results = [NodeResult::Skipped; 16];
    let n = graph.nodes.len().min(16);

    for (i, node) in graph.nodes[..n].iter().enumerate() {
        // Check all deps completed OK
        let deps_ok = node
            .deps
            .iter()
            .all(|&dep| dep < 16 && results[dep] == NodeResult::Ok);
        if !deps_ok {
            results[i] = NodeResult::Skipped;
            continue;
        }
        results[i] = execute_fn(node);
    }
    results
}

/// Build a simple linear graph from DNA id list.
pub const fn linear_graph(nodes: &'static [CaemNode]) -> CaemGraph {
    CaemGraph { nodes, edges: &[] }
}

/// Phase 2: topological sort for DAG parallel scheduling.
pub fn topo_sort(_graph: &CaemGraph) -> [usize; 16] {
    // IPO-pass: return identity order
    let mut order = [0usize; 16];
    for i in 0..16 {
        order[i] = i;
    }
    order
}
