# RAX-T — Quick Reference

| Component | File | Role |
|-----------|------|------|
| Envelope | core/envelope.rs | Sealed payload + target_tick |
| TickSync | tick/tick_sync.rs | align(local, remote) |
| TickWindow | tick/tick_window.rs | within_window(local, target) |
| TickBarrier | tick/tick_barrier.rs | Multi-shard sync point |
| RaxTProtocol | protocol/rax_t.rs | build_envelope(node, tick) |
| TeleportScheduler | dispatch/scheduler.rs | Queue + execute_ready(tick) |
| QUIC Transport | transport/quic.rs | Physical network layer |

## Default Δ = 2 ticks

## NKC: RAX-T-001..007 (see c/rax-t-tick-sync.canon.ail)

## Global Determinism = same graph + same ticks + same inputs -> same result