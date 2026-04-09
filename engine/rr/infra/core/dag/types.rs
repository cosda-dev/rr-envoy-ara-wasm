use crate::hash::{hash_bytes, hash_node_material};

pub type NodeId = [u8; 32];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeKind {
    Input,
    Execution,
    Artifact,
    ZkCommit,
}

impl NodeKind {
    pub fn as_tag(self) -> u8 {
        match self {
            Self::Input => 1,
            Self::Execution => 2,
            Self::Artifact => 3,
            Self::ZkCommit => 4,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Node {
    pub id: NodeId,
    pub kind: NodeKind,
    pub hash: [u8; 32],
}

impl Node {
    pub fn new(kind: NodeKind, payload: &[u8], parents: &[[u8; 32]]) -> Self {
        let payload_hash = hash_bytes(payload);
        let id = hash_node_material(kind.as_tag(), &payload_hash, parents);
        Self {
            id,
            kind,
            hash: id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Edge {
    pub from: NodeId,
    pub to: NodeId,
    pub label: &'static str,
}

impl Edge {
    pub fn new(from: NodeId, to: NodeId, label: &'static str) -> Self {
        Self { from, to, label }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Dag {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

impl Dag {
    pub fn add_node(&mut self, node: Node) {
        self.nodes.push(node);
    }

    pub fn add_edge(&mut self, edge: Edge) {
        self.edges.push(edge);
    }

    pub fn node_ids(&self) -> Vec<NodeId> {
        self.nodes.iter().map(|n| n.id).collect()
    }
}

