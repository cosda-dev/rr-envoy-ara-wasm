extern crate alloc;

use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrategyContext {
    pub seed: u64,
    pub actor_id: u64,
    pub intent_id: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionNode {
    pub node_id: u64,
    pub engine_id: u64,
    pub input_refs: Vec<u64>,
    pub parameters: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionPlan {
    pub plan_id: u64,
    pub nodes: Vec<ExecutionNode>,
}

pub trait RsmPlanner {
    fn plan(&self, ctx: StrategyContext) -> ExecutionPlan;
}
