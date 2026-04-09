//! dispatch.rs — Executor Trait + Dispatcher
//!
//! Final stage of HASI pipeline.
//! Takes a fully-gated PipelinePacket (route resolved, authority confirmed)
//! and dispatches to the target RFN feature executor.
//!
//! ## Executor Trait Design
//!
//! The `Executor` trait is the bridge between:
//!   - io/hasi (router, no_std) — routes to the right executor
//!   - Native RFN features      — implement Executor via NativeFnExecutor
//!   - hacetime (refine, std)   — implement Executor for WASM capsules
//!                                 via `feature = "io_dispatch"` in hacetime crate
//!
//! This separation preserves no_std purity for io/hasi while allowing
//! hacetime (std+wasmtime) to slot in without forcing std into io layer.
//!
//! Pipeline dispatch strategy by RfnRoute.strategy:
//!   DirectAtom      → look up Executor, call execute()
//!   IpoPass         → ExecResult::Passed (no executor)
//!   TeleportOut     → ExecResult::Teleported (RAC layer handles)
//!   RecursiveEngine → ExecResult::Passed (ME recursion pending)


use crate::ipo::{PipelineError, PipelinePacket};
use crate::rfn_resolver::{ExecutionStrategy, RfnRoute};

// ── ExecResult ────────────────────────────────────────────────────────────────

/// Execution result from a dispatched RFN feature.
#[derive(Debug, Clone, Copy)]
pub enum ExecResult {
    /// Execution completed; output anchored by 32-byte hash.
    Ok { output_hash: [u8; 32] },
    /// IpoPass — route acknowledged, no executor needed.
    Passed,
    /// Forwarded to remote actor via RAC.
    Teleported { target_aid: u64 },
    /// Execution failed with error code.
    Failed { code: u8 },
}

// ── Executor Trait ────────────────────────────────────────────────────────────

/// Executor — abstract execution unit for an RFN feature.
///
/// Implementors:
///   - `NativeFnExecutor`        : wraps fn(&[u8]) pointer (Rust, no_std)
///   - `hacetime::HacetimeEngine`: WASM executor (std, feature = "io_dispatch")
///
/// Design notes:
///   - Takes raw packet bytes (slice) — no alloc required on no_std path
///   - Returns ExecResult (stack-allocated, no heap)
///   - Error path: ExecResult::Failed { code } — never panics
pub trait Executor {
    fn execute(&self, raw: &[u8]) -> ExecResult;
    /// Human-readable executor name (for evidence chain).
    fn name(&self) -> &'static str;
}

// ── NativeFnExecutor — fn pointer adapter ─────────────────────────────────────

/// Wraps a bare function pointer as an Executor.
/// Zero overhead — inlined in release builds.
/// Use for native RFN features (Rust, no_std, deterministic).
pub struct NativeFnExecutor {
    pub f: fn(&[u8]) -> Result<[u8; 32], u8>,
    pub name: &'static str,
}

impl Executor for NativeFnExecutor {
    #[inline(always)]
    fn execute(&self, raw: &[u8]) -> ExecResult {
        match (self.f)(raw) {
            Ok(hash) => ExecResult::Ok { output_hash: hash },
            Err(code) => ExecResult::Failed { code },
        }
    }

    #[inline(always)]
    fn name(&self) -> &'static str {
        self.name
    }
}

// ── Dispatch table entry ──────────────────────────────────────────────────────

/// Registered executor entry keyed by (canon_me, module, feature).
pub struct DispatchEntry {
    pub canon_me: [u8; 2],
    pub module: &'static str,
    pub feature: &'static str,
    pub executor: &'static dyn Executor,
}

// ── Dispatcher ────────────────────────────────────────────────────────────────

/// Maximum registered executors (static table, no alloc).
pub const MAX_DISPATCHERS: usize = 32;

/// Dispatcher — routes resolved RfnRoute to its registered Executor.
pub struct Dispatcher {
    table: [Option<DispatchEntry>; MAX_DISPATCHERS],
    len: usize,
}

impl Dispatcher {
    pub const fn new() -> Self {
        Self {
            table: [
                None, None, None, None, None, None, None, None, None, None, None, None, None, None,
                None, None, None, None, None, None, None, None, None, None, None, None, None, None,
                None, None, None, None,
            ],
            len: 0,
        }
    }

    /// Register an Executor for a specific RFN feature path.
    ///
    /// `executor` must have `'static` lifetime — use static instances.
    pub fn register(
        &mut self,
        canon_me: [u8; 2],
        module: &'static str,
        feature: &'static str,
        executor: &'static dyn Executor,
    ) {
        if self.len < MAX_DISPATCHERS {
            self.table[self.len] = Some(DispatchEntry {
                canon_me,
                module,
                feature,
                executor,
            });
            self.len += 1;
        }
    }

    /// Dispatch a fully-resolved pipeline packet.
    pub fn dispatch<'a>(&self, packet: PipelinePacket<'a>) -> Result<ExecResult, PipelineError> {
        let route = match packet.route {
            Some(r) => r,
            None => return Err(PipelineError::UnresolvableRoute),
        };

        match route.strategy {
            // ── IPO pass/ignore — no executor, forward ───────────────────────
            ExecutionStrategy::IpoPass => Ok(ExecResult::Passed),

            // ── Teleport — RAC layer handles forwarding ───────────────────────
            ExecutionStrategy::TeleportOut => Ok(ExecResult::Teleported {
                target_aid: packet.actor_id,
            }),

            // ── RecursiveEngine — ME recursion (pending) ──────────────────────
            ExecutionStrategy::RecursiveEngine => {
                // Degrade to pass until Macro Engine layer is wired
                Ok(ExecResult::Passed)
            }

            // ── DirectAtom — look up registered executor, call it ─────────────
            ExecutionStrategy::DirectAtom => {
                match self.find_executor(&route) {
                    Some(executor) => Ok(executor.execute(packet.raw)),
                    None => {
                        // No executor registered yet → degrade to IpoPass
                        // (engine may be registered in a future sprint)
                        Ok(ExecResult::Passed)
                    }
                }
            }
        }
    }

    /// Look up executor for a resolved route.
    fn find_executor(&self, route: &RfnRoute) -> Option<&'static dyn Executor> {
        for entry in &self.table[..self.len] {
            if let Some(e) = entry {
                if e.canon_me == route.canon_me
                    && e.module == route.module
                    && e.feature == route.feature
                {
                    return Some(e.executor);
                }
            }
        }
        None
    }
}