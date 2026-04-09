//! rr-core -- Royal Core Runtime (production, no_std, < 5ms SLA)
//!
//! Structure (CSA restructured 2026-03-23):
//!   traits/       -- all trait definitions
//!   kernel/       -- KernelEvent, KernelEventId, NKC/CKA/CKC
//!   state_machine -- PipelineStage, ExecState, StateMachine
//!   scheduler     -- ScheduleTick, Scheduler
//!   memory_guard  -- MemoryBoundary
//!   authority_graph -- AuthorityGraph, AuthorityEnforcer, AraPolicy
//!   acm/arm/bca/rcm/rsm -- domain modules (re-export traits from trust/)
//!   hrh/          -- HrhRegistry, HrhManager, HookVerdict (admit/verdict only)
//!   hbus/         -- CoreHook, HookBus, HookChain, HookBusImpl (execute pipeline)
//!   nkc/cka/ckc   -- kernel adapters
//!   runtime       -- RoydaRuntime<S,M,HR,H,G,A,R,C,B,P> (production generic)
//!   memory        -- authority-tagged bump allocator + slab
//!   evidence/     -- ASTC, APA emitter, ring buffer (consolidated from apa/evidence/security)
//!   rc/           -- DIM builder, Ruleset, RC executor
//!   io/           -- RAC / ABI / API stubs (IPO-pass Phase 1)
//!   mesh/         -- CAEM graph, ASC multisig, node registry, RAC router (was: fabric)
//!
//! Hook split (CSA sealed):
//!   hrh/  = registry + admit verdict (HR generic param)
//!   hbus/ = execution pipeline       (H  generic param)
//!   infra/hooks/ = transport/WASM bridge (not in this crate)

#![cfg_attr(not(feature = "std_stub"), no_std)]
#![forbid(unsafe_code)]

extern crate alloc;

// -- Traits (foundational) ------------------------------------------------
pub mod abi;
pub mod agme;
pub mod ara;
pub mod ipo;
pub mod nep_runtime;
pub mod peg;
pub mod traits;
pub mod orch;
pub mod engine;

// -- Core primitives -------------------------------------------------------
pub mod kernel;
pub mod memory_guard;
pub mod scheduler;
pub mod state_machine;

// -- Authority (trust layer re-exports) ------------------------------------
pub mod acm;
pub mod arm;
pub mod authority_graph;
pub mod bca;
pub mod rcm;
pub mod rsm;

// -- Hook system (SPLIT: hrh=registry, hbus=executor) ---------------------
pub mod hbus;
pub mod hrh;

// -- Kernel adapters -------------------------------------------------------
pub mod cka;
pub mod ckc;
pub mod nkc;

// -- Runtime orchestrator (production generic) ----------------------------
pub mod runtime;

// -- Memory ----------------------------------------------------------------
pub mod memory;

// -- Evidence (consolidated: apa + ring + astc) ---------------------------
pub mod evidence;

// -- Verification stubs ---------------------------------------------------
pub mod verify;

// -- RC pipeline -----------------------------------------------------------
pub mod rc;

// -- IO stubs --------------------------------------------------------------
pub mod io;

// -- Mesh (distributed execution, was: fabric) ----------------------------
pub mod mesh;

// -- APO Replay Kernel (deterministic, no_std) ----------------------------
#[path = "../apr/mod.rs"]
pub mod apr;

// -- Poly Ledger (core logic, zero-deps) ---------------------------------
#[path = "../plb/mod.rs"]
pub mod plb;

// -- Trust Engine (authority weight evolution, no_std) --------------------
pub mod trust;

// Legacy compatibility shim (avoid breaking downstream imports).
pub mod trust_graph {
    pub use crate::trust::*;
}

// -- Deterministic time ----------------------------------------------------
pub mod time;

// -- ASC -> ACM pipeline (trust wired) ------------------------------------
#[path = "../trust/pipeline.rs"]
pub mod trust_pipeline;

// -- Top-level re-exports -------------------------------------------------
pub use apr::{
    Apo, ApoChainState, ApoHeader, ApoHookSnapshot, ApoLink, ApoReplayEngine, ApoSource, ApoState,
    ApoTransportEvidence, StateReducer,
};
pub use cka::{execute_via_cka, CkaError, CkaRequest, CkaResponse};
pub use evidence::apa_emitter::{mint_and_emit, ApaBundle, PlAnchor};
pub use evidence::astc::{validate_astc, Astc, AstcRequired, AstcResult};
pub use evidence::ring::{flush_batch, push_apa_entry};
pub use agme::{AgmeEngine, AgmeImePolicy, ImePolicyIntent};
pub use hbus::{CoreHook, HookBus, HookBusImpl, HookContext, HookResult, HookTypeTag};
pub use hrh::{HookVerdict, HrhManager, HrhRegistry};
pub use kernel::{KernelEvent, KernelEventId};
pub use mesh::{check_quorum, execute_sequential, route, CaemGraph, CaemNode};
pub use nep_runtime::{
    NepLoadError, NepLoader, NepModule, NepOutcome, NepPacket, NepRegistry, NepRegistryError,
    NepRuntime, SlotBinding,
};
pub use plb::{ChainValidator, ForkDetector, ForkPoint, PlbBlock, PolyLedger};
pub use rsm::{BasicRsmPlanner, ExecutionPlan, RacAwarePlanner, RsmPlanner, StrategyContext};
pub use runtime::{RoydaRuntime, RuntimeConfig};
pub use scheduler::ScheduleTick;
pub use state_machine::{ExecState, PipelineStage};
pub use time::ClockSnapshot;
pub use trust::{TrustEdge, TrustEngine, TrustGraph, TrustNode};
pub use trust_pipeline::{build_acm_context, AscInput};
pub use orch::{OrchError, RrOrchestrator};
pub use engine::contract::{EngineContract, EngineContractError};
pub use engine::audit::{
    audit_contract, is_release_ready, minimum_score_by_engine, AuditCode, AuditFinding, AuditReport,
    AuditSeverity,
};
pub use engine::validate::{
    execute_engine, EngineContractRuntime, EngineIpo, EnginePeg, EngineValidateError, ProducesAlr,
    ProducesEvidence, RequiresAuthority, RequiresDim, RequiresRuleset, ValidateEvent, ValidateReport,
    ValidateStage,
};

// -- Integration tests ---------------------------------------------------
#[cfg(test)]
pub mod tests;
