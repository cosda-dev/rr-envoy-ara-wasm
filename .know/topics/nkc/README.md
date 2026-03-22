---
version: v1.5.1
type: SUMMARY
title: NKC v1.5.1 Executive Summary
author: CSA
status: SEALED
seal_date: 2026-03-16
---

# NKC v1.5.1: Nano Kernel Core

## What is NKC?

**NKC is the mandatory authorization gate for the ROSA runtime.**

Located at Layer 3 of the 10-layer ROSA pipeline, NKC answers the fundamental question:

> **"Should this action execute?"**

### Key Innovation

Instead of implicit permissions checked everywhere, NKC implements an **explicit, deterministic authorization gate** that **must pass before any action proceeds.**

No bypasses. No implicit authority. No exceptions.

---

## The Problem NKC Solves

### Without NKC
```
Action arrives → Scattered permission checks → Maybe authorized → Maybe audited
                      (implicit, inconsistent)
                                              ↓
                                    Hard to guarantee safety
                                    Hard to audit decisions
                                    Easy to miss authorization
```

### With NKC
```
Action arrives → Single deterministic gate → AAGA state machine
                 (explicit, atomic)          (6 states, formal)
                                              ↓
                                    Guarantee: authorized before execution
                                    Guarantee: auditable decision trail
                                    Guarantee: no bypasses possible
```

---

## Core Components

### 1. Event Loop

**Role:** Schedule and dispatch actions

- Priority-based queue (fairness + urgency)
- ~1-4K actions/second throughput
- Graceful backpressure under load
- Caching for identity/lease/matrix lookups

**Output:** AuthorizedAction sent to Authority Layer

---

### 2. AAGA Gate

**Role:** Determine if action is authorized

**State Machine (6 states):**
1. **S0: Received** — Validate signature and intent hash
2. **S1: MatrixChecked** — Look up right matrix (has actor right?)
3. **S2: LeaseBound** — Validate lease and scope (within bounds?)
4. **S3: ExecGuarded** — Inject guards (timeout, memory, IO limits)
5. **S4: Mutating** — Create reactor for execution
6. **S5: Completed** — Generate final authorization

**Invariants:**
- ✅ Atomic — All states execute or none
- ✅ Deterministic — Same input → same decision always
- ✅ No bypass — No path around the gate
- ✅ Lease-required — Every action tied to explicit lease

**Performance:** ~1.3ms per action

---

### 3. Authority Model

**Authorization is based on:**
- **Actors** — Who performs the action (human, agent, system)
- **Leases** — Time-bounded permission tokens
- **Right Matrix** — 3D lookup (who→what→right = verdict)

**Key Properties:**
- ✅ Deny-by-default — Nothing allowed unless explicitly granted
- ✅ Traceable — Every right grant recorded
- ✅ Non-escalating — Rights cannot increase unsupervised
- ✅ Authority-ceiling — Actors have max authority limit

---

## ROSA Integration

### ROSA 10-Layer Stack

```
Layer 10: Response        ← Final answer to user
Layer 9:  Commit          ← Commit transaction
Layer 8:  Execution       ← Run the mutation
Layer 7:  Strategy        ← Plan execution
Layer 6:  Reality         ← Reality Reactor spawned
Layer 5:  Governance      ← Global rules enforced
Layer 4:  Authority       ← Authority checks (ACE/HKCS/ARM)
──────────────────────────
Layer 3:  ★ NKC Kernel ★  ← Authorization gate (THIS)
──────────────────────────
Layer 2:  Transport       ← RAC message routing
Layer 1:  Actor           ← User/service initiates action
```

### Position

**Upstream:** RAC (Routing & Causality) delivers `ActorEnvelope` + intent

**Downstream:** Authority Layer (ACE/HKCS/ARM) receives `AuthorizedAction` for verification

**Guarantee:** No Layer 4+ code executes without NKC authorization

---

## Why NKC Matters

### Safety Guarantee
```
Invariant: action.authority_level > 0  ⟹  NKC.AAGA passed ✓
           action.authority_level = 0  ⟹  NKC.AAGA rejected ✗
```

No execution of unauthorized actions. Mathematically guaranteed.

### Audit Trail

Every action has:
- Actor identity (signed)
- Lease binding (time-bounded)
- Right matrix decision (logged)
- Scope match (verified)
- Guard injection (enforced)

→ Full decision trail for compliance and debugging

### Performance

- Event loop: ~1-2ms per action
- Gate latency: ~1.3ms
- Total overhead: ~2-3ms per event
- Throughput: 1K-8K events/sec

Meets real-time requirements while maintaining safety.

---

## Key Guarantees

### NKC Provides

1. **Authorization Guarantee**
   - Every action verified against right matrix
   - Lease must be valid and in-scope
   - Signature verified against actor key

2. **Determinism Guarantee**
   - State machine is formal and atomic
   - Replay-safe (same input → same output)
   - No race conditions or semantic gaps

3. **Audit Guarantee**
   - All decisions logged (state transitions, verdicts)
   - Evidence bundle per action
   - Causality preserved

4. **No-Bypass Guarantee**
   - No path around the gate
   - All actions routed through AAGA
   - System privilege audited separately

---

## Document Structure

| Zone | Purpose | Contains |
|------|---------|----------|
| **C** | Canonical | Core definition, AAGA state machine |
| **D** | Data | Type specs, lease model |
| **X** | Execution | Event loop, gate implementation |
| **A** | Actors | Identity binding, delegation |
| **G** | Governance | Authority layer integration |
| **R** | Rules | Right matrix, authorization rules |

**Total:** 11 documents (~4,150 lines) covering every aspect of NKC

→ See [INDEX.md](INDEX.md) for detailed navigation

---

## Quick Start

### For Architects
1. Read: [Core Definition](csa-nkc-core-definition.ail)
2. Understand: AAGA as the gate
3. Time: ~20 minutes

### For Engineers
1. Read: [Core Definition](csa-nkc-core-definition.ail)
2. Study: [Datatypes](datatypes.ail)
3. Study: [AAGA State Machine](csa-nkc-aaga-state-machine.ail)
4. Implement: [Gate Implementation](csa-nkc-gate-implementation.ail)
5. Time: ~3 hours

### For Security Teams
1. Study: [Lease Model](lease-model.ail)
2. Study: [Actor Binding](actor-binding.ail)
3. Study: [Matrix Rules](matrix-rules.ail)
4. Review: [Authority Integration](authority-integration.ail)
5. Time: ~2 hours

---

## Canonical Properties

NKC achieves the following canonical properties:

✅ **Authority-First** — Gate before computation

✅ **Fail-Closed** — Deny by default, allow by exception

✅ **Deterministic** — Formal state machine, no ambiguity

✅ **Lease-Based** — Time-bounded, explicit authority tokens

✅ **Single Gate** — One decision point for all actions

✅ **Auditable** — Full trail from actor to guard injection

✅ **Performant** — ~2-3ms overhead at 1-8K throughput

✅ **Composable** — Integrates cleanly with Authority/Governance

---

## Status & Stability

**Version:** v1.5.1

**Status:** Production-ready specification

**Sealed:** 2026-03-16

**Authority:** CSA (Computing Systems Authority)

This is the canonical specification for NKC. All implementations must conform to these specifications to guarantee the canonical properties.

---

## Next Steps

1. **Review** the core definitions (30 min)
2. **Study** AAGA state machine (1 hour)
3. **Examine** type specifications (1 hour)
4. **Implement** gate and event loop
5. **Integrate** with Authority Layer
6. **Test** against canonical properties
7. **Deploy** to ROSA runtime

---

For detailed information, **see [INDEX.md](INDEX.md)** for file-by-file navigation and reading paths.

**Questions?** Refer to the appropriate zone document for your question type.
