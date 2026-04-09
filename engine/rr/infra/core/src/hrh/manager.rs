// [CANON] HRH Manager - Core Authority Registry
// Verified by Sodina | CGE Engine 5.2

extern crate alloc;

use alloc::vec::Vec;

use crate::hrh::types::{
    HookIpoFrame, HookIpoOutput, HookIpoProcess, HookPayload, HookStage, HookType, HookVerdict, RegisteredHook,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HookDispatchEvent {
    pub hook_id: crate::hrh::types::HookId,
    pub hook_type: HookType,
    pub ipo: HookIpoFrame,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HrhDispatchReport {
    pub stage: HookStage,
    pub final_verdict: HookVerdict,
    pub processed: usize,
    pub passed: usize,
    pub events: Vec<HookDispatchEvent>,
}

pub struct HrhManager {
    /// Registry of hooks grouped by HookType
    /// ghook -> ahook -> khook -> hook -> shook
    ghook: Vec<RegisteredHook>,
    ahook: Vec<RegisteredHook>,
    khook: Vec<RegisteredHook>,
    hook: Vec<RegisteredHook>,
    shook: Vec<RegisteredHook>,
}

impl HrhManager {
    pub fn new() -> Self {
        Self {
            ghook: Vec::new(),
            ahook: Vec::new(),
            khook: Vec::new(),
            hook: Vec::new(),
            shook: Vec::new(),
        }
    }

    /// Register a hook; returns false if hook_id already exists.
    pub fn register(&mut self, h_type: HookType, hook: RegisteredHook) -> bool {
        if self.contains_id(hook.id) {
            return false;
        }
        let bucket = self.bucket_mut(h_type);
        bucket.push(hook);
        bucket.sort_by(RegisteredHook::cmp_queue);
        true
    }

    pub fn dispatch_chain(&self, payload: &HookPayload) -> HookVerdict {
        self.dispatch_chain_ipo(payload).final_verdict
    }

    pub fn dispatch_chain_ipo(&self, payload: &HookPayload) -> HrhDispatchReport {
        let stage = payload.stage();
        let mut processed = 0usize;
        let mut passed = 0usize;
        let mut events = Vec::new();

        for h_type in HookType::execution_order().iter() {
            if *h_type == HookType::Khook && !payload.has_soul_context() {
                passed += 1;
                events.push(HookDispatchEvent {
                    hook_id: crate::hrh::types::HookId(0),
                    hook_type: *h_type,
                    ipo: HookIpoFrame {
                        input: payload.ipo_input(),
                        process: HookIpoProcess::Pass,
                        output: HookIpoOutput::Permit,
                    },
                });
                continue;
            }

            let bucket = self.bucket(*h_type);
            for hook in bucket {
                processed += 1;
                let verdict = (hook.entry_point)(payload);
                let output = match verdict {
                    HookVerdict::Permit => HookIpoOutput::Permit,
                    HookVerdict::Reject(_) => HookIpoOutput::Reject,
                    HookVerdict::Violation(_) => HookIpoOutput::Violation,
                };
                events.push(HookDispatchEvent {
                    hook_id: hook.id,
                    hook_type: *h_type,
                    ipo: HookIpoFrame {
                        input: payload.ipo_input(),
                        process: HookIpoProcess::Process,
                        output,
                    },
                });

                if Self::is_hard_stop(*h_type, verdict) {
                    return HrhDispatchReport {
                        stage,
                        final_verdict: verdict,
                        processed,
                        passed,
                        events,
                    };
                }
            }
        }

        HrhDispatchReport {
            stage,
            final_verdict: HookVerdict::Permit,
            processed,
            passed,
            events,
        }
    }

    fn is_hard_stop(h_type: HookType, verdict: HookVerdict) -> bool {
        match verdict {
            HookVerdict::Violation(_) => true,
            HookVerdict::Reject(_) => matches!(h_type, HookType::Ghook | HookType::Ahook),
            HookVerdict::Permit => false,
        }
    }

    fn contains_id(&self, id: crate::hrh::types::HookId) -> bool {
        self.ghook.iter().any(|h| h.id == id)
            || self.ahook.iter().any(|h| h.id == id)
            || self.khook.iter().any(|h| h.id == id)
            || self.hook.iter().any(|h| h.id == id)
            || self.shook.iter().any(|h| h.id == id)
    }

    fn bucket(&self, h_type: HookType) -> &Vec<RegisteredHook> {
        match h_type {
            HookType::Ghook => &self.ghook,
            HookType::Ahook => &self.ahook,
            HookType::Khook => &self.khook,
            HookType::Hook => &self.hook,
            HookType::Shook => &self.shook,
        }
    }

    fn bucket_mut(&mut self, h_type: HookType) -> &mut Vec<RegisteredHook> {
        match h_type {
            HookType::Ghook => &mut self.ghook,
            HookType::Ahook => &mut self.ahook,
            HookType::Khook => &mut self.khook,
            HookType::Hook => &mut self.hook,
            HookType::Shook => &mut self.shook,
        }
    }
}

impl Default for HrhManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use core::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Mutex;

    use super::HrhManager;
    use crate::hrh::types::{
        HookId, HookPayload, HookRejection, HookStage, HookType, HookVerdict, HookViolation, RegisteredHook,
        FLAG_STAGE_EXECUTE,
    };

    static ORDER: AtomicU32 = AtomicU32::new(0);
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn ghook_entry(_payload: &HookPayload) -> HookVerdict {
        let prev = ORDER.load(Ordering::SeqCst);
        assert_eq!(prev, 0);
        ORDER.store(1, Ordering::SeqCst);
        HookVerdict::Permit
    }

    fn ahook_entry(_payload: &HookPayload) -> HookVerdict {
        let prev = ORDER.load(Ordering::SeqCst);
        assert_eq!(prev, 1);
        ORDER.store(2, Ordering::SeqCst);
        HookVerdict::Permit
    }

    fn khook_entry(_payload: &HookPayload) -> HookVerdict {
        let prev = ORDER.load(Ordering::SeqCst);
        assert_eq!(prev, 2);
        ORDER.store(3, Ordering::SeqCst);
        HookVerdict::Permit
    }

    fn hook_entry(_payload: &HookPayload) -> HookVerdict {
        let prev = ORDER.load(Ordering::SeqCst);
        assert_eq!(prev, 3);
        ORDER.store(4, Ordering::SeqCst);
        HookVerdict::Permit
    }

    fn shook_entry(_payload: &HookPayload) -> HookVerdict {
        let prev = ORDER.load(Ordering::SeqCst);
        assert_eq!(prev, 4);
        ORDER.store(5, Ordering::SeqCst);
        HookVerdict::Permit
    }

    fn ghook_violate(_payload: &HookPayload) -> HookVerdict {
        ORDER.store(1, Ordering::SeqCst);
        HookVerdict::Violation(HookViolation { code: 7 })
    }

    fn ahook_should_not_run(_payload: &HookPayload) -> HookVerdict {
        ORDER.store(2, Ordering::SeqCst);
        HookVerdict::Reject(HookRejection { code: 9 })
    }

    #[test]
    fn dispatch_order_full_chain() {
        let _guard = TEST_LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut hrh = HrhManager::new();

        let hook = |id, entry| RegisteredHook {
            id: HookId(id),
            priority: 1,
            weight: 1,
            entry_point: entry,
        };

        hrh.register(HookType::Ghook, hook(1, ghook_entry));
        hrh.register(HookType::Ahook, hook(2, ahook_entry));
        hrh.register(HookType::Khook, hook(3, khook_entry));
        hrh.register(HookType::Hook, hook(4, hook_entry));
        hrh.register(HookType::Shook, hook(5, shook_entry));

        let payload = HookPayload {
            soul_context: Some(&[1]),
            flags: 0,
            actor_level: 5,
        };

        let verdict = hrh.dispatch_chain(&payload);
        assert!(matches!(verdict, HookVerdict::Permit));
        assert_eq!(ORDER.load(Ordering::SeqCst), 5);
    }

    #[test]
    fn dispatch_circuit_break_on_violation() {
        let _guard = TEST_LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut hrh = HrhManager::new();

        hrh.register(
            HookType::Ghook,
            RegisteredHook {
                id: HookId(10),
                priority: 1,
                weight: 1,
                entry_point: ghook_violate,
            },
        );
        hrh.register(
            HookType::Ahook,
            RegisteredHook {
                id: HookId(11),
                priority: 1,
                weight: 1,
                entry_point: ahook_should_not_run,
            },
        );

        let payload = HookPayload {
            soul_context: None,
            flags: 0,
            actor_level: 5,
        };

        let verdict = hrh.dispatch_chain(&payload);
        assert!(matches!(verdict, HookVerdict::Violation(_)));
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn dispatch_ipo_reports_stage_and_pass() {
        let _guard = TEST_LOCK.lock().unwrap();
        let mut hrh = HrhManager::new();
        hrh.register(
            HookType::Khook,
            RegisteredHook {
                id: HookId(21),
                priority: 1,
                weight: 1,
                entry_point: khook_entry,
            },
        );

        let payload = HookPayload {
            soul_context: None,
            flags: FLAG_STAGE_EXECUTE,
            actor_level: 5,
        };
        let report = hrh.dispatch_chain_ipo(&payload);

        assert_eq!(report.stage, HookStage::Execute);
        assert_eq!(report.passed, 1); // khook skipped (pass)
        assert_eq!(report.processed, 0);
        assert_eq!(report.events.len(), 1);
        assert!(matches!(report.events[0].ipo.process, crate::hrh::types::HookIpoProcess::Pass));
        assert!(matches!(report.final_verdict, HookVerdict::Permit));
    }
}
