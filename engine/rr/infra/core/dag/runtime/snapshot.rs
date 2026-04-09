#[derive(Clone, Debug)]
pub struct FlowNode {
    pub id: String,
    pub kind: String,
    pub payload_hash: String,
}

#[derive(Clone, Debug)]
pub struct FlowEdge {
    pub from: String,
    pub to: String,
}

#[derive(Clone, Debug)]
pub struct FlowSnapshot {
    pub nodes: Vec<FlowNode>,
    pub edges: Vec<FlowEdge>,
    pub sha256: String,
}

impl FlowSnapshot {
    pub fn edge_pairs(&self) -> Vec<(String, String)> {
        self.edges
            .iter()
            .map(|e| (e.from.clone(), e.to.clone()))
            .collect()
    }
}
