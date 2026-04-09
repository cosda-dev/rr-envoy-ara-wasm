use crate::hooks::{HookRegistry, HookStage};

pub struct DagExecutor {
    pub hooks: HookRegistry,
}

impl DagExecutor {
    pub async fn execute(&self, order: Vec<String>) {
        for node_id in order {
            self.hooks.run(HookStage::PreProcess, &node_id);
            self.hooks.run(HookStage::Execute, &node_id);
            self.hooks.run(HookStage::PostProcess, &node_id);
            self.hooks.run(HookStage::Validation, &node_id);
        }
    }
}
