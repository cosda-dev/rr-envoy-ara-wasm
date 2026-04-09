use crate::hooks::{HookRegistry, HookStage};
use crate::scheduler::topo::topo_sort;

pub mod snapshot;

pub use snapshot::{FlowEdge, FlowNode, FlowSnapshot};

pub struct DageRuntime {
    pub hooks: HookRegistry,
}

impl DageRuntime {
    pub async fn submit_snapshot(&self, snapshot: &FlowSnapshot) {
        let order = topo_sort(&snapshot.edge_pairs());
        for node_id in order {
            self.hooks.run(HookStage::PreProcess, &node_id);
            self.hooks.run(HookStage::Execute, &node_id);
            self.hooks.run(HookStage::PostProcess, &node_id);
            self.hooks.run(HookStage::Validation, &node_id);
        }
    }
}
