//! ARE-grade execution pipeline (RAC → HASI → RFN → RSME → HACETO → EXEC → ALR).

use heapless::{FnvIndexMap, Vec};

use rr_infra_io_hasi::{
    dispatch::ExecResult, HasiRouter, PipelineError, PipelinePacket, RouterContext,
};

use crate::alr::{build_snapshot, build_ze_proof_merkle, empty_proof, Alr, AlrStatus, PartialAlr};
use crate::cancel_graph::{CancelGraphOps, CancelReason};
use crate::runtime::{RuntimeLoop, StepEvent};
use crate::scheduler;
use crate::streaming::{
    should_emit, status_for_phase, AlrEmitter, NoopAlrEmitter, StreamPolicy, StreamRecorder,
};
use crate::task;
use crate::task_tree::TaskTreeOps;
use crate::trace::{hash_bytes, Phase, TraceEvent};

pub struct PlannedTask<'a> {
    pub id: task::TaskId,
    pub parent: Option<task::TaskId>,
    pub priority: task::Priority,
    pub weight: scheduler::AscWeight,
    pub payload: &'a [u8],
}

pub struct ExecutionPlan<'a, const N: usize> {
    pub root: task::TaskId,
    pub tasks: Vec<PlannedTask<'a>, N>,
}

pub trait RsmStrategy<'a, const N: usize> {
    fn plan(&self, packet: PipelinePacket<'a>, ctx: &RouterContext) -> ExecutionPlan<'a, N>;
}

/// Pass-through RSME stub: single task for the packet payload.
pub struct PassThroughRsm;

impl<'a, const N: usize> RsmStrategy<'a, N> for PassThroughRsm {
    fn plan(&self, packet: PipelinePacket<'a>, _ctx: &RouterContext) -> ExecutionPlan<'a, N> {
        let root = task::TaskId(packet.actor_id);
        let mut tasks = Vec::new();
        let _ = tasks.push(PlannedTask {
            id: root,
            parent: None,
            priority: task::Priority::Normal,
            weight: scheduler::AscWeight(1),
            payload: packet.raw,
        });
        ExecutionPlan { root, tasks }
    }
}

pub fn run_pipeline<'a, S, R, T, C, RS, const N: usize>(
    router: &HasiRouter,
    runtime: &mut RuntimeLoop<S, R, T, C>,
    rsm: &RS,
    envelope: &'a [u8],
) -> Result<Alr, PipelineError>
where
    S: scheduler::Scheduler,
    R: task::TaskRegistry,
    T: TaskTreeOps,
    C: CancelGraphOps,
    RS: RsmStrategy<'a, N>,
{
    let mut emitter = NoopAlrEmitter;
    run_pipeline_streaming(
        router,
        runtime,
        rsm,
        envelope,
        &mut emitter,
        StreamPolicy::disabled(),
    )
}

pub fn run_pipeline_streaming<'a, S, R, T, C, RS, E, const N: usize>(
    router: &HasiRouter,
    runtime: &mut RuntimeLoop<S, R, T, C>,
    rsm: &RS,
    envelope: &'a [u8],
    emitter: &mut E,
    policy: StreamPolicy,
) -> Result<Alr, PipelineError>
where
    S: scheduler::Scheduler,
    R: task::TaskRegistry,
    T: TaskTreeOps,
    C: CancelGraphOps,
    RS: RsmStrategy<'a, N>,
    E: AlrEmitter,
{
    // HASI: decode + ACE/HKCS + RFN (pass-through on unbuilt gates).
    let (packet, mut ctx) = match router.route_only(envelope) {
        Ok(v) => v,
        Err((err, ctx)) => {
            let alr = deny_alr(err, ctx, task::TaskId(0));
            emitter.emit_final(&alr);
            return Ok(alr);
        }
    };

    if packet.route.is_none() {
        let alr = deny_alr(PipelineError::UnresolvableRoute, ctx, task::TaskId(0));
        emitter.emit_final(&alr);
        return Ok(alr);
    }

    // RSME (pass-through stub for now).
    ctx.record_gate("RSME", true);
    let plan = rsm.plan(packet, &ctx);

    if plan.tasks.is_empty() {
        let alr = Alr {
            status: AlrStatus::Blocked,
            output_hash: [0u8; 32],
            task_root: plan.root,
            context: ctx,
            trace_root: [0u8; 32],
            event_count: 0,
            ze_proof: empty_proof([0u8; 32], [0u8; 32], [0u8; 32]),
            asc_signatures: Vec::new(),
            ledger_anchor: None,
        };
        emitter.emit_final(&alr);
        return Ok(alr);
    }

    // Inject task graph into HACETO runtime.
    let mut payloads: FnvIndexMap<task::TaskId, &'a [u8], N> = FnvIndexMap::new();
    let mut id_map: FnvIndexMap<task::TaskId, task::TaskId, N> = FnvIndexMap::new();
    let mut root_runtime: Option<task::TaskId> = None;
    for t in plan.tasks.iter() {
        let parent_runtime = t.parent.and_then(|pid| id_map.get(&pid).copied());
        let spec = task::TaskSpec {
            aid: task::ActorId(packet.actor_id),
            dim_snapshot: task::DimSnapshotRef(0),
            authority_scope: task::ScopeMask(0),
            energy_budget: task::EnergyUnits(packet.remaining_energy),
            priority: t.priority,
            weight: t.weight,
        };
        let id =
            runtime
                .register_task(spec, parent_runtime)
                .map_err(|_| PipelineError::Rejected {
                    gate: "HACETO",
                    code: 0x10,
                })?;
        runtime.scheduler_mut().register(id, t.priority);
        let _ = payloads.insert(id, t.payload);
        let _ = id_map.insert(t.id, id);
        if t.parent.is_none() && root_runtime.is_none() {
            root_runtime = Some(id);
        }
    }
    ctx.record_gate("HACETO", true);

    // Tick loop: cancel propagation + WRR scheduling + executor dispatch.
    let root = match root_runtime {
        Some(id) => id,
        None => {
            let alr = Alr {
                status: AlrStatus::Blocked,
                output_hash: [0u8; 32],
                task_root: plan.root,
                context: ctx,
                trace_root: [0u8; 32],
                event_count: 0,
                ze_proof: empty_proof([0u8; 32], [0u8; 32], [0u8; 32]),
                asc_signatures: Vec::new(),
                ledger_anchor: None,
            };
            emitter.emit_final(&alr);
            return Ok(alr);
        }
    };

    let mut last = ExecResult::Passed;
    let mut steps = 0usize;
    let max_steps = plan.tasks.len();
    let mut stream = StreamRecorder::<32>::new(root);

    while let Some(event) = runtime.step_with_cancel_event(root) {
        steps += 1;
        match event {
            StepEvent::Cancelled(id) => {
                let reason = runtime.cancel_ref().cancel_reason(id);
                let trace_event = TraceEvent {
                    task_id: id,
                    parent_id: runtime.tree_ref().parent_of(id),
                    phase: Phase::Cancel,
                    ts: runtime.tick().0,
                    causality_hash: causality_hash(id, runtime.tree_ref().parent_of(id)),
                    input_hash: [0u8; 32],
                    output_hash: [0u8; 32],
                    cancel_reason: Some(reason),
                };
                let root_hash = stream.record(&trace_event);
                if should_emit(&policy, stream.event_count(), trace_event.phase) {
                    let snapshot = build_snapshot(
                        root_hash,
                        stream.event_count(),
                        trace_event.ts,
                        [0u8; 32],
                        ctx.dim_snapshot.0,
                    );
                    let partial = PartialAlr {
                        status: status_for_phase(trace_event.phase),
                        snapshot,
                        trace_root: root_hash,
                        event_count: stream.event_count(),
                        signature: None,
                    };
                    emitter.emit_partial(&partial);
                }
            }
            StepEvent::Executed(id) => {
                let payload = payloads.get(&id).copied().unwrap_or(packet.raw);
                let exec_packet = PipelinePacket {
                    raw: payload,
                    route: packet.route,
                    actor_level: packet.actor_level,
                    actor_id: packet.actor_id,
                    nonce: packet.nonce,
                    scope_bits: packet.scope_bits,
                    remaining_energy: packet.remaining_energy,
                    epoch: packet.epoch,
                };

                let input_hash = hash_bytes(payload);
                let parent = runtime.tree_ref().parent_of(id);
                let ts = runtime.tick().0;

                let event_start = TraceEvent {
                    task_id: id,
                    parent_id: parent,
                    phase: Phase::Start,
                    ts,
                    causality_hash: causality_hash(id, parent),
                    input_hash,
                    output_hash: [0u8; 32],
                    cancel_reason: None,
                };
                let root_hash = stream.record(&event_start);
                if should_emit(&policy, stream.event_count(), event_start.phase) {
                    let snapshot = build_snapshot(
                        root_hash,
                        stream.event_count(),
                        event_start.ts,
                        [0u8; 32],
                        ctx.dim_snapshot.0,
                    );
                    let partial = PartialAlr {
                        status: status_for_phase(event_start.phase),
                        snapshot,
                        trace_root: root_hash,
                        event_count: stream.event_count(),
                        signature: None,
                    };
                    emitter.emit_partial(&partial);
                }

                // AEP metering boundary is now explicit in pipeline evidence.
                ctx.record_gate("AEP", packet.remaining_energy > 0);

                last = router.dispatch.dispatch(exec_packet)?;
                // AEPE backend is not built yet in this phase: explicit pass-through audit.
                ctx.record_gate("AEPE", true);
                let ok = matches!(
                    last,
                    ExecResult::Ok { .. } | ExecResult::Passed | ExecResult::Teleported { .. }
                );
                ctx.record_gate("EXEC", ok);

                let output_hash = match last {
                    ExecResult::Ok { output_hash } => output_hash,
                    ExecResult::Passed => [0u8; 32],
                    ExecResult::Teleported { target_aid } => {
                        let mut out = [0u8; 32];
                        out[..8].copy_from_slice(&target_aid.to_le_bytes());
                        out
                    }
                    ExecResult::Failed { .. } => [0u8; 32],
                };

                let event_complete = TraceEvent {
                    task_id: id,
                    parent_id: parent,
                    phase: Phase::Complete,
                    ts,
                    causality_hash: causality_hash(id, parent),
                    input_hash,
                    output_hash,
                    cancel_reason: None,
                };
                let root_hash = stream.record(&event_complete);
                if should_emit(&policy, stream.event_count(), event_complete.phase) {
                    let snapshot = build_snapshot(
                        root_hash,
                        stream.event_count(),
                        event_complete.ts,
                        [0u8; 32],
                        ctx.dim_snapshot.0,
                    );
                    let partial = PartialAlr {
                        status: status_for_phase(event_complete.phase),
                        snapshot,
                        trace_root: root_hash,
                        event_count: stream.event_count(),
                        signature: None,
                    };
                    emitter.emit_partial(&partial);
                }

                if let ExecResult::Failed { .. } = last {
                    runtime
                        .cancel_mut()
                        .cancel_with_reason(id, CancelReason::RuleViolation);
                }
            }
        }

        if steps >= max_steps {
            break;
        }
    }

    let trace_root = stream.root();
    let ze = build_ze_proof_merkle(trace_root, [0u8; 32], ctx.dim_snapshot.0);

    let (status, output_hash) = match last {
        ExecResult::Ok { output_hash } => (AlrStatus::Accepted, output_hash),
        ExecResult::Passed => (AlrStatus::Accepted, [0u8; 32]),
        ExecResult::Teleported { target_aid } => {
            let mut out = [0u8; 32];
            out[..8].copy_from_slice(&target_aid.to_le_bytes());
            (AlrStatus::Accepted, out)
        }
        ExecResult::Failed { .. } => (AlrStatus::Rejected, [0u8; 32]),
    };

    let alr = Alr {
        status,
        output_hash,
        task_root: root,
        context: ctx,
        trace_root,
        event_count: stream.event_count(),
        ze_proof: ze,
        asc_signatures: Vec::new(),
        ledger_anchor: None,
    };

    emitter.emit_final(&alr);
    Ok(alr)
}

fn deny_alr(err: PipelineError, ctx: RouterContext, task_root: task::TaskId) -> Alr {
    let _ = err;
    let ze = empty_proof([0u8; 32], [0u8; 32], ctx.dim_snapshot.0);
    Alr {
        status: AlrStatus::Rejected,
        output_hash: [0u8; 32],
        task_root,
        context: ctx,
        trace_root: [0u8; 32],
        event_count: 0,
        ze_proof: ze,
        asc_signatures: Vec::new(),
        ledger_anchor: None,
    }
}

fn causality_hash(task_id: task::TaskId, parent: Option<task::TaskId>) -> [u8; 32] {
    let mut buf = [0u8; 16];
    buf[..8].copy_from_slice(&task_id.0.to_le_bytes());
    buf[8..].copy_from_slice(&parent.map(|p| p.0).unwrap_or(0).to_le_bytes());
    hash_bytes(&buf)
}
