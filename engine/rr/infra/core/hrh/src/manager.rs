//! hrh/manager.rs — HrhManager: Hook Resolution Hub (admit/verdict)
//! GAKES v2: G→A→X→K→H→E→S→RC→AR
//! Role: registry + ordering + dispatch_chain → HookVerdict
//! Does NOT execute hooks — only admits/rejects.
extern crate alloc;
use alloc::vec::Vec;
use crate::types::{
    HookId, HookPayload, HookType, HookVerdict, HookRejection,
    HookViolation, RegisteredHook,
};

pub struct HrhManager {
    ghook:  Vec<RegisteredHook>,  // governance
    ahook:  Vec<RegisteredHook>,  // authority (Rust ONLY)
    xhook:  Vec<RegisteredHook>,  // security/anomaly (immune system)
    khook:  Vec<RegisteredHook>,  // knowledge/soul
    hook:   Vec<RegisteredHook>,  // execute core
    ehook:  Vec<RegisteredHook>,  // economy
    shook:  Vec<RegisteredHook>,  // surface/UI
    rchook: Vec<RegisteredHook>,  // rule contract
    arhook: Vec<RegisteredHook>,  // actor rights (Rust ONLY)
}

impl HrhManager {
    pub fn new() -> Self {
        Self {
            ghook: Vec::new(), ahook: Vec::new(), xhook: Vec::new(),
            khook: Vec::new(), hook:  Vec::new(), ehook: Vec::new(),
            shook: Vec::new(), rchook:Vec::new(), arhook:Vec::new(),
        }
    }

    /// Register hook; returns false if hook_id duplicate.
    pub fn register(&mut self, hook: RegisteredHook) -> bool {
        if self.contains_id(hook.id) { return false; }
        let bucket = self.bucket_mut(hook.hook_type);
        bucket.push(hook);
        bucket.sort_by(RegisteredHook::cmp_queue);
        true
    }

    /// GAKES v2 dispatch: G→A→X→K→H→E→S→RC→AR
    /// Xhook: security violation = immediate Violation (hard stop)
    /// Khook: Reject is soft (skip, not abort)
    pub fn dispatch_chain(&self, payload: &HookPayload) -> HookVerdict {
        for hook_type in HookType::execution_order() {
            // Khook: skip if no soul context
            if hook_type == HookType::Khook && !payload.has_soul_context() {
                continue;
            }

            let bucket = self.bucket(hook_type);
            for hook in bucket {
                // D10: Authority gate — actor_level <= min_authority (lower = more privileged)
                if payload.actor_level > hook.min_authority {
                    // Rust-ONLY hooks: authority violation → immediate Violation
                    if hook.hook_type.rust_only() {
                        return HookVerdict::Violation(HookViolation { code: 401 });
                    }
                    // Authority-capable hooks: soft Reject
                    if hook.hook_type.can_abort() {
                        return HookVerdict::Reject(HookRejection { code: 403 });
                    }
                    continue; // skip non-critical
                }

                let verdict = (hook.entry_point)(payload);
                match verdict {
                    HookVerdict::Violation(_) => return verdict, // always hard stop
                    HookVerdict::Reject(_) => {
                        // Xhook: Reject escalates to Violation (security breach)
                        if hook_type == HookType::Xhook {
                            return HookVerdict::Violation(HookViolation { code: 403 });
                        }
                        // Ghook/Ahook: Reject is hard stop
                        if matches!(hook_type, HookType::Ghook | HookType::Ahook) {
                            return verdict;
                        }
                        // Khook/Shook: Reject is soft skip (continue chain)
                    }
                    HookVerdict::Permit => {}
                }
            }
        }
        HookVerdict::Permit
    }

    fn contains_id(&self, id: HookId) -> bool {
        let all: [&Vec<RegisteredHook>; 9] = [
            &self.ghook, &self.ahook, &self.xhook, &self.khook,
            &self.hook,  &self.ehook, &self.shook,
            &self.rchook,&self.arhook,
        ];
        all.iter().any(|b| b.iter().any(|h| h.id == id))
    }

    fn bucket(&self, t: HookType) -> &Vec<RegisteredHook> {
        match t {
            HookType::Ghook  => &self.ghook,  HookType::Ahook  => &self.ahook,
            HookType::Xhook  => &self.xhook,  HookType::Khook  => &self.khook,
            HookType::Hook   => &self.hook,    HookType::Ehook  => &self.ehook,
            HookType::Shook  => &self.shook,   HookType::RcHook => &self.rchook,
            HookType::ArHook => &self.arhook,
        }
    }

    fn bucket_mut(&mut self, t: HookType) -> &mut Vec<RegisteredHook> {
        match t {
            HookType::Ghook  => &mut self.ghook,  HookType::Ahook  => &mut self.ahook,
            HookType::Xhook  => &mut self.xhook,  HookType::Khook  => &mut self.khook,
            HookType::Hook   => &mut self.hook,    HookType::Ehook  => &mut self.ehook,
            HookType::Shook  => &mut self.shook,   HookType::RcHook => &mut self.rchook,
            HookType::ArHook => &mut self.arhook,
        }
    }
}

impl Default for HrhManager { fn default() -> Self { Self::new() } }
