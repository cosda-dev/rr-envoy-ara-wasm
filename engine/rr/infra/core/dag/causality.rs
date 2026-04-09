use std::collections::{HashMap, VecDeque};

use crate::types::{Dag, NodeId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CausalityLock {
    pub parent: [u8; 32],
    pub sequence: u64,
    pub deps: Vec<[u8; 32]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CausalityError {
    SelfLoop,
    UnknownNode,
    Cycle,
}

impl Dag {
    pub fn validate_causality(&self) -> Result<(), CausalityError> {
        let mut indegree: HashMap<NodeId, usize> = HashMap::new();
        let mut graph: HashMap<NodeId, Vec<NodeId>> = HashMap::new();
        let node_ids: std::collections::BTreeSet<NodeId> = self.node_ids().into_iter().collect();

        for id in &node_ids {
            indegree.entry(*id).or_insert(0);
        }

        for edge in &self.edges {
            if edge.from == edge.to {
                return Err(CausalityError::SelfLoop);
            }
            if !node_ids.contains(&edge.from) || !node_ids.contains(&edge.to) {
                return Err(CausalityError::UnknownNode);
            }
            graph.entry(edge.from).or_default().push(edge.to);
            *indegree.entry(edge.to).or_insert(0) += 1;
        }

        let mut q: VecDeque<NodeId> = indegree
            .iter()
            .filter_map(|(k, d)| if *d == 0 { Some(*k) } else { None })
            .collect();

        let mut visited = 0usize;
        while let Some(node) = q.pop_front() {
            visited += 1;
            if let Some(nexts) = graph.get(&node) {
                for n in nexts {
                    if let Some(d) = indegree.get_mut(n) {
                        *d -= 1;
                        if *d == 0 {
                            q.push_back(*n);
                        }
                    }
                }
            }
        }

        if visited == node_ids.len() {
            Ok(())
        } else {
            Err(CausalityError::Cycle)
        }
    }

    pub fn topo_order(&self) -> Result<Vec<NodeId>, CausalityError> {
        self.validate_causality()?;

        let mut indegree: HashMap<NodeId, usize> = HashMap::new();
        let mut graph: HashMap<NodeId, Vec<NodeId>> = HashMap::new();
        for id in self.node_ids() {
            indegree.insert(id, 0);
        }
        for edge in &self.edges {
            graph.entry(edge.from).or_default().push(edge.to);
            *indegree.entry(edge.to).or_insert(0) += 1;
        }

        let mut q: VecDeque<NodeId> = indegree
            .iter()
            .filter_map(|(k, d)| if *d == 0 { Some(*k) } else { None })
            .collect();
        let mut out = Vec::with_capacity(indegree.len());
        while let Some(node) = q.pop_front() {
            out.push(node);
            if let Some(nexts) = graph.get(&node) {
                for n in nexts {
                    if let Some(d) = indegree.get_mut(n) {
                        *d -= 1;
                        if *d == 0 {
                            q.push_back(*n);
                        }
                    }
                }
            }
        }
        Ok(out)
    }
}

