use std::collections::HashMap;

use super::HookStage;

pub type HookFn = fn(&str);

pub struct HookRegistry {
    pub map: HashMap<HookStage, Vec<(u32, HookFn)>>,
}

impl HookRegistry {
    pub fn new() -> Self {
        Self { map: HashMap::new() }
    }

    pub fn register(&mut self, stage: HookStage, priority: u32, f: HookFn) {
        self.map.entry(stage).or_default().push((priority, f));
    }

    pub fn run(&self, stage: HookStage, node_id: &str) {
        if let Some(hooks) = self.map.get(&stage) {
            let mut sorted = hooks.clone();
            sorted.sort_by_key(|h| h.0);
            for (_, f) in sorted {
                f(node_id);
            }
        }
    }
}
