# HACETO — Quick Reference

| Component | File | Role |
|-----------|------|------|
| LogicalClock | clock/logical_clock.rs | Ahron-aligned tick counter |
| HacetoTask | task/task.rs | Authority-bound fiber |
| TaskQueue | queue/priority_queue.rs | Deterministic BinaryHeap |
| TickScheduler | scheduler/tick_scheduler.rs | Core deterministic driver |
| GraphExecutor | scheduler/graph_executor.rs | DAGE node resolver |
| ShardSync | shard/shard_sync.rs | max(local, remote) alignment |
| HacetoRuntime | runtime/runtime.rs | Orchestrator |

## NKC: HCT-001..007 (see c/haceto-deterministic.canon.ail)

## vs tokio

```
tokio:  event loop, non-deterministic
haceto: tick + priority queue, deterministic, auditable
```

## SLA: < 5ms local, < 20ms shard drift