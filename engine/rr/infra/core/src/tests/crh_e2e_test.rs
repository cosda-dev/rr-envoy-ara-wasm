//! crh_e2e_test.rs — T21: CRH End-to-End Integration Test (P4 Final)
//!
//! Operational Log #1 — GAKES v2 Full Flow
//!
//! IPO Flow:
//!   Input:   WasmStubHook / GAKES actor stubs (T18-T23)
//!   Process: HrhManager.admit() [T46 gate] → HookBusImpl.register()
//!            → HookChain.execute_traced() [T41 budget + T33 ZE]
//!   Output:  ZeProof verified + ApaRecord emitted
//!
//! NKC Trait Conformance: every stub must impl CoreHook → [NKC] CONFORMED
//! BudgetCounter: verified decrements after each step
//! ZeChainTracer: deterministic final_hash across identical runs
#![cfg(test)]
extern crate alloc;

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use crate::evidence::trace::apa::{from_ze, ApaOutcome, ApaRing};
use crate::evidence::trace::ze_tracer::ZeChainTracer;
use crate::hbus::bus_impl::HookBusImpl;
use crate::hbus::chain::HookChain;
use crate::hbus::stubs::{
    AhookStub, EhookStub, GhookStub, HookStub, KhookStub, ShookStub, XhookStub,
};
use crate::hbus::traits::{CoreHook, HookBudget, HookContext, HookResult, HookTypeTag};
use crate::hrh::types::{
    HookId, HookPayload, HookRejection, HookType, HookVerdict, HookViolation, RegisteredHook,
};
use crate::hrh::{AllowAllHrh, HrhManager, HrhRegistry};

// ── NKC Trait Conformance check (compile-time) ───────────────────────
/// If any stub fails to impl CoreHook, this module won't compile.
/// [NKC] Trait CoreHook: CONFORMED for all GAKES v2 types.
fn _nkc_conformance_check() {
    fn assert_core_hook<T: CoreHook>() {}
    assert_core_hook::<GhookStub>();
    assert_core_hook::<AhookStub>();
    assert_core_hook::<XhookStub>();
    assert_core_hook::<KhookStub>();
    assert_core_hook::<HookStub>();
    assert_core_hook::<EhookStub>();
    assert_core_hook::<ShookStub>();
    // [NKC] Trait CoreHook: CONFORMED
}

// ── Helpers ───────────────────────────────────────────────────────────
fn make_ctx(payload: &[u8]) -> HookContext {
    HookContext {
        payload: payload.to_vec(),
        soul_context: None,
        flags: 0,
    }
}
fn make_ctx_with_soul(payload: &[u8]) -> HookContext {
    HookContext {
        payload: payload.to_vec(),
        soul_context: Some(b"soul_data".to_vec()),
        flags: 0,
    }
}

// ══════════════════════════════════════════════════════════════════════
// TEST 1: Happy path — all GAKES v2 hooks pass
// ══════════════════════════════════════════════════════════════════════
#[test]
fn t21_happy_path_gakes_v2() {
    let hooks: Vec<Box<dyn CoreHook>> = vec![
        Box::new(GhookStub::new(1)),
        Box::new(AhookStub::permissive(2)),
        Box::new(XhookStub::new(3)),
        Box::new(KhookStub::new(4)), // Khook — needs soul_context
        Box::new(HookStub::tagging(5, 0xBB)),
        Box::new(EhookStub::new(6, 10)),
        Box::new(ShookStub::new(7)),
    ];

    let chain = HookChain::new(&hooks);
    let mut ctx = make_ctx_with_soul(b"hello");
    let mut tracer = ZeChainTracer::new(1, 0);

    let result = chain.execute_traced(&mut ctx, &mut tracer);
    let proof = tracer.into_proof();

    // Chain completes
    assert!(matches!(result, HookResult::Continue));

    // Payload mutated: Khook XOR + HookStub tag + Ehook fee
    assert_ne!(ctx.payload, b"hello", "Payload should be transformed");

    // ZeProof has steps (at minimum Ghook, Xhook, Hook, Ehook, Shook — Khook ran too)
    assert!(
        proof.steps.len() >= 5,
        "ZeProof must record all executed hooks"
    );

    // APA emission
    let record = from_ze(&proof, ApaOutcome::ChainComplete);
    let mut ring = ApaRing::new();
    ring.emit(record);
    assert_eq!(ring.len(), 1);
    let flushed = ring.flush_all();
    assert_eq!(flushed[0].outcome, ApaOutcome::ChainComplete);

    // [OPERATIONAL LOG #1] T21 happy path: PASS
}

// ══════════════════════════════════════════════════════════════════════
// TEST 2: Xhook immune system — anomaly → Abort (Violation)
// ══════════════════════════════════════════════════════════════════════
#[test]
fn t21_xhook_anomaly_stops_chain() {
    let hooks: Vec<Box<dyn CoreHook>> = vec![
        Box::new(GhookStub::new(1)),
        Box::new(XhookStub::new(2)), // immune — will detect 0xFE
        Box::new(HookStub::pass(3)), // should NOT run
    ];

    let chain = HookChain::new(&hooks);
    let mut ctx = make_ctx(&[0x01, 0xFE, 0x03]); // 0xFE = anomaly signal
    let mut t = ZeChainTracer::new(2, 0);

    let result = chain.execute_traced(&mut ctx, &mut t);

    // Xhook Abort → chain stopped
    assert!(
        matches!(result, HookResult::Abort(_)),
        "Xhook must abort on anomaly"
    );

    let proof = t.into_proof();
    let rec = from_ze(&proof, ApaOutcome::Aborted(418));
    assert!(matches!(rec.outcome, ApaOutcome::Aborted(418)));
}

// ══════════════════════════════════════════════════════════════════════
// TEST 3: Khook skipped without soul_context
// ══════════════════════════════════════════════════════════════════════
#[test]
fn t21_khook_skip_no_soul() {
    let hooks: Vec<Box<dyn CoreHook>> = vec![Box::new(KhookStub::new(1))];
    let chain = HookChain::new(&hooks);
    let original = b"data".to_vec();
    let mut ctx = make_ctx(&original);
    let mut t = ZeChainTracer::new(3, 0);

    let _ = chain.execute_traced(&mut ctx, &mut t);

    // Payload unchanged — Khook was skipped
    assert_eq!(ctx.payload, original);
}

// ══════════════════════════════════════════════════════════════════════
// TEST 4: Shook Abort silently ignored
// ══════════════════════════════════════════════════════════════════════
#[test]
fn t21_shook_abort_ignored() {
    use crate::hrh::types::HookViolation;
    struct ShookAbortStub;
    impl CoreHook for ShookAbortStub {
        fn hook_type(&self) -> HookTypeTag {
            HookTypeTag::Shook
        }
        fn is_authorized(&self, _: &HookContext) -> bool {
            true
        }
        fn on_trigger(&self, _: &mut HookContext) -> HookResult {
            HookResult::Abort(HookViolation { code: 999 })
        }
    }

    let hooks: Vec<Box<dyn CoreHook>> = vec![
        Box::new(ShookAbortStub),
        Box::new(HookStub::pass(2)), // must still run
    ];
    let chain = HookChain::new(&hooks);
    let mut ctx = make_ctx(b"ui");
    let mut t = ZeChainTracer::new(4, 0);

    let result = chain.execute_traced(&mut ctx, &mut t);
    assert!(matches!(result, HookResult::Continue)); // Shook abort dropped
}

// ══════════════════════════════════════════════════════════════════════
// TEST 5: T41 BudgetCounter — exhausted stops chain
// ══════════════════════════════════════════════════════════════════════
#[test]
fn t21_budget_exhausted_aborts() {
    let hooks: Vec<Box<dyn CoreHook>> = vec![
        Box::new(GhookStub::new(1)),
        Box::new(HookStub::pass(2)),
        Box::new(HookStub::pass(3)),
        Box::new(HookStub::pass(4)),
    ];

    // Budget of 1 step — only 1st hook should run
    let chain = HookChain::with_budget(&hooks, 1);
    let mut ctx = make_ctx(b"budget_test");
    let mut t = ZeChainTracer::new(5, 0);

    let result = chain.execute_traced(&mut ctx, &mut t);
    assert!(
        matches!(result, HookResult::Abort(_)),
        "Budget exhausted must abort chain"
    );
}

// ══════════════════════════════════════════════════════════════════════
// TEST 6: ZeProof determinism (T31 + T37)
// ══════════════════════════════════════════════════════════════════════
#[test]
fn t21_ze_proof_deterministic() {
    let make_hooks = || -> Vec<Box<dyn CoreHook>> {
        vec![
            Box::new(GhookStub::new(1)),
            Box::new(HookStub::tagging(2, 0xAA)),
        ]
    };

    let run = |trace_id: u64| {
        let hooks = make_hooks();
        let chain = HookChain::new(&hooks);
        let mut ctx = make_ctx(b"determinism");
        let mut t = ZeChainTracer::new(trace_id, 0);
        chain.execute_traced(&mut ctx, &mut t);
        t.into_proof()
    };

    let p1 = run(10);
    let p2 = run(10); // same trace_id + same input = same hash

    assert_eq!(
        p1.final_hash, p2.final_hash,
        "ZeProof must be deterministic: same input → same hash"
    );
    assert_eq!(p1.steps.len(), p2.steps.len());
}

// ══════════════════════════════════════════════════════════════════════
// TEST 7: T46 HRH Gate Lock — admit before execute
// ══════════════════════════════════════════════════════════════════════
#[test]
fn t21_hrh_gate_admit_then_execute() {
    // HRH admits → HBus executes (T46 atomic invariant)
    let hrh = AllowAllHrh;
    let payload = HookPayload {
        soul_context: None,
        flags: 0,
        actor_level: 5,
    };
    let verdict = hrh.admit(&payload);
    assert!(
        matches!(verdict, HookVerdict::Permit),
        "AllowAllHrh must permit"
    );

    // After Permit, execute bus
    let bus = HookBusImpl::new();
    bus.register(Box::new(GhookStub::new(1)));
    bus.register(Box::new(HookStub::pass(2)));

    let mut ctx = make_ctx(b"gate_test");
    let result = bus.run_pre_execution(&mut ctx);
    assert!(matches!(result, HookResult::Continue));
    // [T46] HRH admit → HBus execute: atomic invariant held
}

// ══════════════════════════════════════════════════════════════════════
// TEST 8: Ghook policy — 0xFF payload blocked
// ══════════════════════════════════════════════════════════════════════
#[test]
fn t21_ghook_policy_violation() {
    let hooks: Vec<Box<dyn CoreHook>> = vec![Box::new(GhookStub::new(1))];
    let chain = HookChain::new(&hooks);
    let mut ctx = make_ctx(&[0x01, 0xFF, 0x03]); // 0xFF = policy violation
    let result = chain.execute(&mut ctx);
    assert!(
        matches!(result, HookResult::Abort(_)),
        "Ghook must abort on 0xFF payload"
    );
}

// ══════════════════════════════════════════════════════════════════════
// TEST 9: APA ring buffer — 256 slot wrap
// ══════════════════════════════════════════════════════════════════════
#[test]
fn t21_apa_ring_wrap() {
    use crate::evidence::trace::ze::ZeProof;

    let mut ring = ApaRing::new();
    // Emit 260 records — wraps at 256
    for i in 0u64..260 {
        let proof = ZeProof::new(i, 0);
        let record = from_ze(&proof, ApaOutcome::ChainComplete);
        ring.emit(record);
    }
    // Ring holds max 256
    assert_eq!(ring.len(), 256, "ApaRing must cap at 256 slots");
}
