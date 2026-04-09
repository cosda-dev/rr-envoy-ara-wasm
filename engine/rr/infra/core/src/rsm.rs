extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

pub use crate::traits::rsm::{ExecutionNode, ExecutionPlan, RsmPlanner, StrategyContext};

pub struct BasicRsmPlanner;

impl BasicRsmPlanner {
    pub const fn new() -> Self {
        Self
    }

    fn seed_ids(ctx: &StrategyContext) -> (u64, u64, u64) {
        let base = ctx.seed.wrapping_mul(31).wrapping_add(0x9e37_79b9);
        (base ^ 0xA1, base ^ 0xB2, base ^ 0xC3)
    }
}

impl RsmPlanner for BasicRsmPlanner {
    fn plan(&self, ctx: StrategyContext) -> ExecutionPlan {
        let (n1, n2, n3) = Self::seed_ids(&ctx);

        let node1 = ExecutionNode {
            node_id: n1,
            engine_id: 0xE1,
            input_refs: Vec::new(),
            parameters: vec![],
        };

        let node2 = ExecutionNode {
            node_id: n2,
            engine_id: 0xE2,
            input_refs: vec![node1.node_id],
            parameters: vec![],
        };

        let node3 = ExecutionNode {
            node_id: n3,
            engine_id: 0xE3,
            input_refs: vec![node2.node_id],
            parameters: vec![],
        };

        ExecutionPlan {
            plan_id: ctx.seed ^ 0x5A5A_5A5A,
            nodes: vec![node1, node2, node3],
        }
    }
}

pub struct RacAwarePlanner;

impl RacAwarePlanner {
    pub const fn new() -> Self {
        Self
    }

    fn engine_for(ctx: &StrategyContext, idx: u64) -> u64 {
        (ctx.actor_id ^ 0xA11A_A11A).wrapping_add(ctx.intent_id.wrapping_mul(7)) ^ idx
    }
}

impl RsmPlanner for RacAwarePlanner {
    fn plan(&self, ctx: StrategyContext) -> ExecutionPlan {
        let base = ctx.seed.wrapping_mul(13).wrapping_add(0xBEEF_F00D);
        let n1 = base ^ 0x01;
        let n2 = base ^ 0x02;
        let n3 = base ^ 0x03;

        let node1 = ExecutionNode {
            node_id: n1,
            engine_id: Self::engine_for(&ctx, 1),
            input_refs: Vec::new(),
            parameters: vec![],
        };

        let node2 = ExecutionNode {
            node_id: n2,
            engine_id: Self::engine_for(&ctx, 2),
            input_refs: vec![node1.node_id],
            parameters: vec![],
        };

        let node3 = ExecutionNode {
            node_id: n3,
            engine_id: Self::engine_for(&ctx, 3),
            input_refs: vec![node2.node_id],
            parameters: vec![],
        };

        ExecutionPlan {
            plan_id: ctx.seed ^ ctx.actor_id ^ ctx.intent_id,
            nodes: vec![node1, node2, node3],
        }
    }
}
