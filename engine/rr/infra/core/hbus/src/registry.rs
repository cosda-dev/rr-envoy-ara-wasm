extern crate alloc;

use super::traits::{CoreHook, HookTypeTag};
use alloc::boxed::Box;
use alloc::vec::Vec;

/// HookRegistry — 9-bucket GAKES v2 lifecycle manager
/// Order: Ghook→Ahook→Xhook→Khook→Hook→Ehook→Shook→RcHook→ArHook
pub struct HookRegistry {
    ghook: Vec<Box<dyn CoreHook>>,  // governance
    ahook: Vec<Box<dyn CoreHook>>,  // authority (Rust ONLY)
    xhook: Vec<Box<dyn CoreHook>>,  // security/anomaly
    khook: Vec<Box<dyn CoreHook>>,  // knowledge/soul
    hook: Vec<Box<dyn CoreHook>>,   // execute core
    ehook: Vec<Box<dyn CoreHook>>,  // economy/pricing
    shook: Vec<Box<dyn CoreHook>>,  // surface/UI
    rchook: Vec<Box<dyn CoreHook>>, // rule contract
    arhook: Vec<Box<dyn CoreHook>>, // actor rights (Rust ONLY)
}

impl HookRegistry {
    pub fn new() -> Self {
        Self {
            ghook: Vec::new(),
            ahook: Vec::new(),
            xhook: Vec::new(),
            khook: Vec::new(),
            hook: Vec::new(),
            ehook: Vec::new(),
            shook: Vec::new(),
            rchook: Vec::new(),
            arhook: Vec::new(),
        }
    }

    fn bucket_mut(&mut self, tag: HookTypeTag) -> &mut Vec<Box<dyn CoreHook>> {
        match tag {
            HookTypeTag::Ghook => &mut self.ghook,
            HookTypeTag::Ahook => &mut self.ahook,
            HookTypeTag::Xhook => &mut self.xhook,
            HookTypeTag::Khook => &mut self.khook,
            HookTypeTag::Hook => &mut self.hook,
            HookTypeTag::Ehook => &mut self.ehook,
            HookTypeTag::Shook => &mut self.shook,
            HookTypeTag::RcHook => &mut self.rchook,
            HookTypeTag::ArHook => &mut self.arhook,
        }
    }

    fn bucket(&self, tag: HookTypeTag) -> &Vec<Box<dyn CoreHook>> {
        match tag {
            HookTypeTag::Ghook => &self.ghook,
            HookTypeTag::Ahook => &self.ahook,
            HookTypeTag::Xhook => &self.xhook,
            HookTypeTag::Khook => &self.khook,
            HookTypeTag::Hook => &self.hook,
            HookTypeTag::Ehook => &self.ehook,
            HookTypeTag::Shook => &self.shook,
            HookTypeTag::RcHook => &self.rchook,
            HookTypeTag::ArHook => &self.arhook,
        }
    }

    pub fn register(&mut self, hook: Box<dyn CoreHook>) {
        let tag = hook.hook_type();
        let bucket = self.bucket_mut(tag);
        bucket.push(hook);
        // Stable sort: weight DESC, priority ASC (deterministic per T31)
        bucket.sort_by(|a, b| {
            b.weight()
                .cmp(&a.weight())
                .then_with(|| a.priority().cmp(&b.priority()))
        });
    }

    pub fn deregister_all(&mut self) {
        self.ghook.clear();
        self.ahook.clear();
        self.xhook.clear();
        self.khook.clear();
        self.hook.clear();
        self.ehook.clear();
        self.shook.clear();
        self.rchook.clear();
        self.arhook.clear();
    }

    /// Iterate in GAKES v2 order: G→A→X→K→H→E→S→RC→AR
    /// Closure returns false to stop early (circuit breaker).
    pub fn for_each_ordered<F: FnMut(&Box<dyn CoreHook>) -> bool>(&self, mut f: F) {
        for bucket in [
            &self.ghook,
            &self.ahook,
            &self.xhook,
            &self.khook,
            &self.hook,
            &self.ehook,
            &self.shook,
            &self.rchook,
            &self.arhook,
        ] {
            for hook in bucket {
                if !f(hook) {
                    return;
                }
            }
        }
    }

    pub fn get_bucket(&self, tag: HookTypeTag) -> &[Box<dyn CoreHook>] {
        self.bucket(tag)
    }

    pub fn len(&self) -> usize {
        self.ghook.len()
            + self.ahook.len()
            + self.xhook.len()
            + self.khook.len()
            + self.hook.len()
            + self.ehook.len()
            + self.shook.len()
            + self.rchook.len()
            + self.arhook.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}