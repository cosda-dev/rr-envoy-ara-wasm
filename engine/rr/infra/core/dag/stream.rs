use crate::types::NodeId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DagEvent {
    NodeCreated(NodeId),
    EdgeCreated(NodeId, NodeId),
    NodeExecuted(NodeId),
    ArtifactProduced(NodeId),
}

pub trait DagStream: Send + Sync {
    fn emit(&self, ev: DagEvent);
}

