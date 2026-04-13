---
version: v1.5.1
type: CANONICAL_SPEC
title: NKC Documentation Index
author: CSA
status: SEALED
seal_date: 2026-03-16
---

# NKC v1.5.1 Knowledge Base Index

## Quick Navigation

### Core Concepts (Start Here)
1. **[meta.ail](/nkc/meta.ail)** — Topic metadata, zone organization, dependencies
2. **[README.md](/nkc/README.md)** — Executive summary, key innovations

### Canonical Specifications

#### Zone C: Canonical 
Foundational definitions and architecture.

- **[csa-nkc-core-definition.ail](/nkc/c/csa-nkc-core-definition.ail)** 
  - NKC definition and role in ROSA
  - Three core components (Event Loop, Delegation, AAGA Gate)
  - Design principles and guarantees
  - **Read first** for architecture overview

- **[csa-nkc-aaga-state-machine.ail](/nkc/c/csa-nkc-aaga-state-machine.ail)**
  - Formal AAGA state machine (S0-S5 + errors)
  - State definitions and transitions
  - Invariants and mathematical semantics
  - **Read for** precise gate behavior

#### Zone D: Data Structures
Type definitions and data models.

- **[csa-nkc-datatypes.ail](/nkc/d/csa-nkc-datatypes.ail)**
  - Rust-like type signatures
  - Core types: ActionID, LeaseID, KernelEvent, ArAction, AuthorizedAction
  - GuardSet, RightMatrix definitions
  - **Read for** precise type specification

- **[csa-nkc-lease-model.ail](/nkc/d/csa-nkc-lease-model.ail)**
  - Complete lease lifecycle (Issuance → Binding → Execution → Completion)
  - Scope definition and matching algorithm
  - Delegation model with depth limits
  - Revocation mechanisms (time-based, cascade)
  - **Read for** authorization token model

#### Zone X: Execution
Runtime implementations and mechanisms.

- **[csa-nkc-kernel-event-loop.ail](/nkc/x/csa-nkc-kernel-event-loop.ail)**
  - Event loop architecture (priority queue, scheduling)
  - Event enqueue/dequeue logic
  - NKC processor delegation verification
  - Dispatch to downstream Authority Layer
  - **Read for** scheduling and throughput

- **[csa-nkc-gate-implementation.ail](/nkc/x/csa-nkc-gate-implementation.ail)**
  - Runtime AAGA gate implementation
  - S0-S5 state machine code
  - Scope matching algorithm
  - Audit trail and evidence generation
  - **Read for** practical gate implementation

#### Zone A: Actors
Actor model and identity binding.

- **[csa-nkc-actor-binding.ail](/nkc/a/csa-nkc-actor-binding.ail)**
  - Actor ID format (name@realm)
  - Actor types (AH=Human, AG=Agent, AT=Technical)
  - DelegationTable structure and lifecycle
  - Identity verification (signature, realm, ceiling)
  - **Read for** actor identity model

#### Zone G: Governance
Authority layer integration.

- **[csa-nkc-authority-integration.ail](/nkc/g/csa-nkc-authority-integration.ail)**
  - Integration pipeline (ACE, HKCS, ARM)
  - AuthorityVerdict generation
  - Authority level calculation (ADM)
  - Constraints from authority checks
  - **Read for** authority layer coupling

#### Zone R: Rules
Authorization rules and right matrix.

- **[csa-nkc-matrix-rules.ail](/nkc/r/csa-nkc-matrix-rules.ail)**
  - Right matrix specification (3D lookup)
  - Right classes (Read, Write, Execute, etc.)
  - Delegation rules and privilege escalation prevention
  - Conditional rights
  - **Read for** authorization decision logic

---

## Reading Paths

### Path 1: Executive Overview (30 min)
For: Architects, project managers, stakeholders
1. README.md (~5 min)
2. meta.ail (~5 min)
3. csa-nkc-core-definition.ail:Sections 1-3 (~10 min)
4. csa-nkc-aaga-state-machine.ail:States diagram (~10 min)

**Outcome:** Understand NKC role, AAGA concept, ROSA position

---

### Path 2: Implementation (2-3 hours)
For: Engineers implementing NKC
1. csa-nkc-core-definition.ail (full) (~30 min)
2. csa-nkc-aaga-state-machine.ail (full) (~30 min)
3. csa-nkc-datatypes.ail (full) (~30 min)
4. csa-nkc-gate-implementation.ail (full) (~45 min)
5. csa-nkc-kernel-event-loop.ail (full) (~30 min)
6. csa-nkc-lease-model.ail:Scope matching (~15 min)

**Outcome:** Ready to implement NKC kernel

---

### Path 3: Security & Authority (1.5 hours)
For: Security engineers, authority system designers
1. csa-nkc-actor-binding.ail (full) (~30 min)
2. csa-nkc-lease-model.ail (full) (~30 min)
3. csa-nkc-matrix-rules.ail (full) (~30 min)
4. csa-nkc-authority-integration.ail (full) (~20 min)

**Outcome:** Understand authority binding, lease lifecycle, matrix rules

---

### Path 4: Integration (1 hour)
For: Systems integrating with NKC (downstream)
1. csa-nkc-core-definition.ail:Integration points (~10 min)
2. csa-nkc-kernel-event-loop.ail:Dispatch section (~15 min)
3. csa-nkc-authority-integration.ail (full) (~25 min)
4. csa-nkc-gate-implementation.ail:Audit trail (~10 min)

**Outcome:** Understand NKC output, Authority Layer input

---

### Path 5: Governance & Rules (1.5 hours)
For: Governance system designers
1. csa-nkc-actor-binding.ail:Delegation semantics (~20 min)
2. csa-nkc-lease-model.ail:Delegation chains (~25 min)
3. csa-nkc-matrix-rules.ail (full) (~30 min)
4. csa-nkc-authority-integration.ail:ADM model (~15 min)

**Outcome:** Understand rule enforcement, authority escalation prevention

---

## Key Concepts Map

```
NKC (Layer 3)
├─ Event Loop
│  └─ [Kernel Event Loop spec]
│
├─ AAGA Gate
│  ├─ State 0: Received → signature validation
│  ├─ State 1: MatrixChecked → right matrix lookup
│  ├─ State 2: LeaseBound → lease validation
│  ├─ State 3: ExecGuarded → guard injection
│  ├─ State 4: Mutating → reactor spawning
│  └─ State 5: Completed → final authorization
│
├─ Authorization Model
│  ├─ Actors [Actor Binding]
│  ├─ Leases [Lease Model]
│  └─ Matrix [Matrix Rules]
│
└─ Downstream Integration
   └─ Authority Layer [Authority Integration]
```

---

## Cross-References

### AAGA State Machine Details
- **Definition** → csa-nkc-aaga-state-machine.ail
- **Implementation** → csa-nkc-gate-implementation.ail
- **State 1 (Matrix)** → csa-nkc-matrix-rules.ail:Matrix Lookup
- **State 2 (Lease)** → csa-nkc-lease-model.ail:Scope Matching
- **State 3 (Guard)** → csa-nkc-datatypes.ail:GuardSet
- **Audit** → csa-nkc-gate-implementation.ail:Audit Trail

### Authorization Pipeline
- **Actor Identity** → csa-nkc-actor-binding.ail
  └─ **Delegation** → csa-nkc-lease-model.ail:Delegation Semantics
      └─ **Lease Binding** → csa-nkc-aaga-state-machine.ail:State 2
          └─ **Right Lookup** → csa-nkc-matrix-rules.ail
              └─ **Authority Verdict** → csa-nkc-authority-integration.ail

### Type Specifications
- **Core Types** → csa-nkc-datatypes.ail
- **ActorRecord** → csa-nkc-actor-binding.ail:Actor Record Structure
- **Lease** → csa-nkc-lease-model.ail:Lease Structure
- **RightMatrix** → csa-nkc-matrix-rules.ail:Matrix Table
- **AuthorizedAction** → csa-nkc-datatypes.ail + Authority Integration

---

## Dependency Graph

```
                    meta.ail
                       ↓
            csa-nkc-core-definition ← START
             ↙          ↓          ↖
            ↙           ↓           ↖
    datatypes    state-machine    lease-model
      ↓ ↓            ↓ ↓             ↓
      ↓ ↓            ↓ ↓             ↓
    gate-impl    (uses states)  (binding check)
      ↓              ↓               ↓
      ↓              ↓               ↓
   event-loop   [Matrix Rules]  actor-binding
      ↓              ↓               ↓
      └──────────────┴───────────────┴──→ authority-integration

ROSA Layer: upstream (RAC) → NKC → downstream (Authority)
```

---

## Document Statistics

| Zone | File | Size | Type | Status |
|------|------|------|------|--------|
| - | meta.ail | 518 lines | Metadata | ✅ Complete |
| C | core-definition | 294 lines | Canonical | ✅ Complete |
| C | aaga-state-machine | 370 lines | Canonical | ✅ Complete |
| D | datatypes | 315 lines | Data | ✅ Complete |
| D | lease-model | 412 lines | Data | ✅ Complete |
| X | kernel-event-loop | 398 lines | Execution | ✅ Complete |
| X | gate-implementation | 330 lines | Execution | ✅ Complete |
| A | actor-binding | 280 lines | Actor | ✅ Complete |
| G | authority-integration | 385 lines | Governance | ✅ Complete |
| R | matrix-rules | 380 lines | Rules | ✅ Complete |
| - | README.md | 90 lines | Summary | ✅ Complete |
| - | INDEX.md | THIS FILE | Navigation | ✅ Complete |

**Total Knowledge Base:** ~4,150 lines of formal NKC specification

---

## Glossary Quick Links

| Term | File | Section |
|------|------|---------|
| AAGA | aaga-state-machine | Overview |
| ActorID | datatypes | Core Types |
| AuthorizedAction | datatypes / authority-integration | Structure |
| Authority Ceiling | actor-binding | Authority Ceiling |
| Capability Token | authority-integration | HKCS |
| Constraint | authority-integration | Constraint Model |
| GuardSet | datatypes | GuardSet |
| Lease | lease-model | Lease Structure |
| RightMatrix | matrix-rules | Right Matrix Concept |
| Scope Matching | lease-model | Scope Matching Algorithm |
| System Privilege | matrix-rules | System Privilege Rights |
| Verdict | authority-integration | Authority Verdict |

---

## Making Changes to NKC

### How to Update This KB

1. **Update affected documents** in corresponding zone
2. **Update meta.ail** if dependencies change
3. **Update INDEX.md** (this file) if document added/removed
4. **Reseal** with new date if substantive changes
5. **Record change** in document header

### Versioning

Current version: **v1.5.1**

Next version (if major changes): **v1.5.2** (then v1.6.0)

---

## Contact & Authority

**Knowledge Base Owner:** CSA (Computing Systems Authority)

**Sealed:** 2026-03-16

**Next review:** 2026-04-16

**Status:** Production-ready specification

For questions → Refer to appropriate zone document or contact CSA
