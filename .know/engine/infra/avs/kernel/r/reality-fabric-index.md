# REALITY FABRIC — Infra + Poly Ledger Index

> engine/infra/{avs/kernel, refine/haceto, io/rax} + engine/me/poly
> Era 5 | CSA | v1.0.0 | 2026-03-21
> Source: T:/docs/rosa/rosa/uni-surface-clean.txt (XRM/HACETO/RAX-T/GSC specs)

---

## Stack Overview

```
XAEM Graph (execution graph)
  -> XVC Compiler (visual -> graph)
    -> XRM Dart (orchestration layer)
      -> XRM Kernel/Rust (execution layer)   <- infra/avs/kernel/
        -> HACETO Runtime (deterministic)    <- infra/refine/haceto/
          -> AXE Dispatch (multi-runtime)
          -> RAX-T Teleport (distributed)    <- infra/io/rax/
            -> SDM commit
              -> GSC / Poly Ledger           <- me/poly/
                -> Anchor (O-zone, immutable)
                  -> Economy (AFO/APA)
```

---

## infra/avs/kernel/ (XRM Kernel — Rust)

| File | Content |
|------|---------|
| c/xrm-kernel.canon.ail | Entity, crate structure, execution flow, NKC XKN-001..007 |
| d/xrm-kernel-dev.md | Cargo.toml, Dart FFI init, test examples |
| e/xrm-kernel-engineering.ail | GraphScheduler, ShardRouter, TeleportEngine, WasmSandbox, FFI bridge |
| r/xrm-kernel-reference.md | Component table, error types |
| x/xrm-kernel-experiments.ail | TEE, WASM JIT, WASM kernel |

---

## infra/refine/haceto/ (HACETO Deterministic Runtime)

| File | Content |
|------|---------|
| c/readme.ail | v1 — Authority-aware fiber scheduler (existing) |
| c/rax-runtime-binding.ail | HACETO ↔ RAX binding (existing) |
| c/haceto-deterministic.canon.ail | v2 — Tick scheduler + graph executor + NKC HCT-001..007 |
| d/haceto-dev-guide.md | Cargo.toml, task registration, XRM integration |
| r/haceto-reference.md | Component table, vs tokio comparison |
| x/haceto-experiments.ail | no_std, vector clock, energy economy |

---

## infra/io/rax/ (RAX-T Tick-Synchronized Teleport)

| File | Content |
|------|---------|
| c/rax-t-tick-sync.canon.ail | Tick-aligned teleport, Envelope+target_tick, NKC RAX-T-001..007 |
| d/rax-t-dev-guide.md | Send/receive patterns |
| e/rax-t-engineering.ail | QUIC transport, retry, shard map, integration test |
| r/rax-t-reference.md | Component table, Δ=2 default |
| x/rax-t-experiments.ail | Vector tick, RAX-T over MCP, RDMA |

---

## engine/me/poly/ (Poly Ledger — GSC)

| File | Content |
|------|---------|
| c/gsc-poly-ledger.canon.ail | GlobalState + FebA + Consensus + Block + NKC GSC-001..008 |
| d/gsc-dev-guide.md | Quick integration, single-node dev |
| e/gsc-engineering.ail | GscEngine, economy emit, SDM binding, HACETO integration |
| r/gsc-reference.md | Component table, 8 guarantees |
| x/gsc-experiments.ail | AFO settlement, zkProof, cross-node rollback |

---

## Key Numbers

| Metric | Value |
|--------|-------|
| NKC rules (XRM Kernel) | 7 (XKN-001..007) |
| NKC rules (HACETO) | 7 (HCT-001..007) |
| NKC rules (RAX-T) | 7 (RAX-T-001..007) |
| NKC rules (GSC) | 8 (GSC-001..008) |
| Default teleport Δ | 2 ticks |
| Quorum threshold | 67% ASC weight |
| SLA local sync | < 5ms (HACETO) |
| SLA shard | < 200ms (RAX-T + XRM) |
| Retry policy | 3x with backoff |
| Block finality | Anchor to O-zone |

---

## Reality Fabric Guarantees

```
HACETO:  deterministic execution (same inputs -> same order)
RAX-T:   synchronized teleport (same tick -> same execution time)
GSC:     consistent state (consensus + merkle root)
Poly:    immutable ledger (append-only + anchored)
Economy: enforceable settlement (AFO royalty per execution)
```