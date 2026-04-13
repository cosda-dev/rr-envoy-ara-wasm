---
id: AIL://hace.k.engine.me.race.readme.v1
intent: DOCUMENT_OVERVIEW
status: REFERENCE
locale: vi-85
lang_core: en
version: 1.0.0
title:
  en: "RACE Engine - Overview & Index"
  vi: "Tổng quan & chỉ mục RACE Engine"
---

# RACE Engine - Knowledge Base Overview

**Tiếng Việt**: RACE Engine - Cơ sở Tri Thức Tổng Quan

---

## What is RACE?

**RACE** is the **RAC Macro Engine** that implements COMET-layer logic for RAC protocol operations:
build canonical envelopes, sign, dispatch via exchange/transport, verify returns, and integrate ledger/WAL.

**Tiếng Việt**: RACE là một engine thực thi các lệnh RAC với tính chất xác định được, 
hỗ trợ nhiều runtime, trừu tượng hóa độc phức tạp của RAC từ các developer ứng dụng.

### Problem It Solves

Without RACE:
- ❌ Applications must handle signature creation, envelope encoding, idempotency manually
- ❌ Risk of non-deterministic field encoding (Python dicts, Rust HashMaps)
- ❌ High complexity increases bugs, security vulnerabilities
- ❌ Different implementations per runtime = duplication and divergence

With RACE:
- ✅ **Simple API**: Build envelope → Sign → Dispatch → Verify
- ✅ **Deterministic**: Same input always produces same output across runtimes
- ✅ **Multi-Runtime**: Python, Rust, WebAssembly, Dart/Flutter
- ✅ **Production-Ready**: Ledger-based idempotency, crash recovery, determinism validation
- ✅ **Zero-Trust**: Signature verification at every hop

---

## Knowledge Base Organization

```
ha:/k/engine/me/race/
├── c/                          # CONCEPTS (Foundational)
│   └── race-core-engine-architecture.ail
│       → 6 core components
│       → Determinism contract
│       → Security properties
│
├── x/                          # EXAMPLES (Executable)
│   └── race-macro-scripting-examples.ail
│       → Single-hop invoice approval
│       → Multi-hop federation with fee accumulation
│       → Crash recovery & idempotent retry
│       → Determinism testing
│       → Policy enforcement at build time
│
├── r/                          # REFERENCE (Specifications)
│   └── race-engine-specification.ail
│       → Component API contracts
│       → Data structures (wire format)
│       → Determinism validation matrix
│       → Error handling taxonomy
│       → Implementation checklist
│       → Performance budgets & scaling
│       → Test coverage requirements
│
├── MODULES.md                  # IMPLEMENTATION ROADMAP
│   → 4-phase delivery plan (12 weeks)
│   → Module hierarchy
│   → Success criteria per phase
│   → Dependencies & sequencing
│
└── README.md                   # THIS FILE
    → Navigation & quick start
    → Related systems (RAC, RAC Gateway SM)
```

---

## Quick Start

### For Application Developers

**Goal**: Call a remote service via RAC with automatic signature, envelope, and idempotency.

**Steps**:

1. **Initialize RACE Engine**:
   ```python
   from race import RACEngine
   
   engine = RACEngine(
       keyring="hsm://localhost:5696",  # Production key custody
       ledger_uri="postgresql://ledger-db:5432/race",
       carrier_binding="mcp://mcp-router"
   )
   ```

2. **Build and Send Envelope**:
   ```python
   envelope = engine.build_envelope(
       actor_id="finance-server-01",
       scope="payments.process",  # Narrower than actor's full authority
       rc_id="payment.transfer",
       intent={"amount": 1000, "currency": "USD"}
   )
   
   return_envelope = engine.dispatch(envelope, timeout_ms=5000)
   ```

3. **Verify Return**:
   ```python
   verified = engine.verify_return(
       return_bytes=return_envelope.bytes(),
       call_id=envelope.call_id,
       expected_merkle_root=None  # Single-hop
   )
   
   if verified.status == "OK":
       print(f"Call succeeded, fee charged: {return_envelope.cumulative_fee}")
   ```

**That's it!** RACE handles:
- ✅ Authority narrowing validation
- ✅ Signature creation (Ed25519)
- ✅ Canonical envelope encoding (deterministic)
- ✅ Ledger-based idempotency (safe retries)
- ✅ Return verification (signature + fee validation)

### For RACE Engine Developers

**Goal**: Build/extend the RACE engine itself.

**Read in Order**:
1. [Concepts](c/race-core-engine-architecture.ail) - Understand 6 components & contract
2. [Specifications](r/race-engine-specification.ail) - API, data structures, implementation details
3. [COMET Modules](r/comet-modules-reference.ail) - RAC/RAB/RAM/RAX responsibilities + plugin boundaries
3. [Implementation Roadmap](MODULES.md) - 4-phase delivery plan, module organization

---

## Architecture Layers

```
Application Layer (Your code)
        ↓
[RACE Engine] ← YOU START HERE
├── Macro Orchestrator (workflow execute)
├── Envelope Builder (RC resolve, authority bind, federation plan, encode)
├── Signer (Ed25519 signature)
├── Dispatcher (send via MCP/HTTP)
├── Return Verifier (signature + fee validation)
└── Ledger Manager (crash recovery, idempotency)
        ↓
[RAC Gateway State Machine]
├── Signature verify
├── Authority narrowing check
├── Merkle path sealing
├── Fee computation
└── Ledger commit
        ↓
[RAC Client (RC Executor)]
├── Execute business logic
├── Sign return
└── Return result to gateway
        ↓
[Return through federation path back to RACE]
```

---

## Related systems

### RAC (Remote Actor Call)

**Docs**: `k/topics/rac/README.md`

**What it is**: Zero-trust distributed communication framework with cryptographic proof.

**What RACE does**: Implements the client-side of RAC (envelope building, dispatching, return verification).

**Key concepts**:
- COMET layer: `k/topics/rac/c/comet-architecture-canon.ail`
- Canonical envelope: `k/topics/rac/r/canonical-envelope-spec.ail`
- Boundary invariants: `k/topics/rac/r/boundary-invariants-reference.ail`

### RAC Gateway State Machine

**Document**: `k/topics/rac/state-machine.md`

**What it is**: Server-side processing logic (gateway validation, fee accumulation, routing).

**Interaction with RACE**:
- RACE sends signed envelope → Gateway receives and validates
- Gateway executes RC client → Client returns result
- Gateway signs return envelope → RACE receives and verifies

---

## File Navigation

### Concepts (`c/` directory)

**File**: [race-core-engine-architecture.ail](c/race-core-engine-architecture.ail)

**Contains**:
- Purpose & problem statement
- 6 core components (role + responsibilities)
- Determinism contract (byte-identical outputs)
- Runtime independence (Python/Rust/Wasm/Dart)
- Security properties table
- Ledger-based idempotency flow

**When to Read**: First time understanding RACE architecture

**Time to Read**: 20-30 minutes

---

### Examples (`x/` directory)

**File**: [race-macro-scripting-examples.ail](x/race-macro-scripting-examples.ail)

**Contains** (5 complete examples):

1. **Single-Hop Invoice Approval**
   - Simple call with authority narrowing
   - Python/Rust code side-by-side
   - Shows full lifecycle with ledger

2. **Multi-Hop Federation with Path Sealing**
   - 3-hop payment processing
   - Authority cascading (narrowing at each hop)
   - Merkle sealing to prevent tampering
   - Fee accumulation across hops

3. **Idempotent Retry After Crash**
   - What happens if server crashes mid-dispatch
   - Ledger-based recovery
   - How retry doesn't cause double-execution
   - Query gateway ledger to find result

4. **Determinism Testing**
   - Test vector format
   - Cross-runtime validation (Python/Rust/Wasm)
   - CI/CD integration
   - Test coverage matrix

5. **Policy Enforcement at Build Time**
   - Authority expansion rejection
   - Fee budget validation
   - Scope validity checks
   - Federation path validation

**When to Read**: Want concrete examples of RACE in action

**Time to Read**: 40-50 minutes

---

### Reference (`r/` directory)

**File**: [race-engine-specification.ail](r/race-engine-specification.ail)

**Contains** (8 major sections):

1. **Component Specifications**
   - Tier-by-tier detailed specs
   - Input/output contracts
   - Determinism properties
   - Example code for each

2. **API Contracts**
   - Python API surface (with code examples)
   - Rust trait-based API
   - Error handling

3. **Data Structures**
   - Wire format (byte-level)
   - Envelope structure
   - Field encoding rules

4. **Determinism Guarantees**
   - Testing matrix (Python/Rust/Wasm/Dart)
   - > 100 test vectors
   - Coverage goals

5. **Error Handling**
   - Error taxonomy (hard vs soft failures)
   - Recovery strategies
   - Error codes

6. **Implementation Checklist**
   - All 6 components
   - Testing requirements
   - Documentation requirements
   - Operations requirements

7. **Performance & Scaling**
   - Latency budget (single-hop: ~70ms P50)
   - Throughput (1000 calls/sec per machine)
   - Memory usage per call
   - Ledger write-heavy pattern

8. **Test Coverage Requirements**
   - Determinism testing
   - Security testing
   - Correctness testing
   - Load & chaos testing

**When to Read**: Building RACE or deep-diving into specs

**Time to Read**: 90-120 minutes (detailed reference)

---

### Implementation Roadmap

**File**: [MODULES.md](MODULES.md)

**Contains**:

1. **Module Hierarchy**
   - Directory structure for repository
   - Component organization
   - File naming conventions

2. **4-Phase Delivery Plan**:
   - **Phase 1** (Weeks 1-4): Core engine (types, encoder, signer, RC resolver, federation, ledger)
   - **Phase 2** (Weeks 5-7): Dispatch & verification (caller, verifier, determinism checker)
   - **Phase 3** (Weeks 8-10): Python & Wasm bindings
   - **Phase 4** (Weeks 11-12): Integration & testing

3. **Detailed Feature Breakdown**
   - Per-component implementation steps
   - Database schemas (PostgreSQL/SQLite)
   - Test coverage per component

4. **Success Criteria**
   - Functional: All components + APIs
   - Performance: Latency targets
   - Determinism: Cross-runtime validation
   - Documentation: Complete coverage

**When to Read**: Planning implementation or assigning work

**Time to Read**: 60-90 minutes

---

## Key Concepts Glossary

| Concept | Definition | Tiếng Việt |
|---------|-----------|-----------|
| **Call ID** | Deterministic 16-byte identifier: SHA256(actor\\|scope\\|intent\\|nonce)[0..16] | Mã gọi |
| **Envelope** | Cryptographically signed message containing call metadata | Bì thư ký tên |
| **Authority** | Which scopes an actor is authorized to call | Quyền hạn |
| **Narrowing** | Reducing scope from server to each gateway (one-way) | Thu hẹp |
| **Federation** | Multi-hop call path with Merkle sealing | Liên kết |
| **Merkle Root** | Hash proving all hops are genuine (tampering detected if modified) | Gốc cây Merkle |
| **Determinism** | Same input always produces same output (all runtimes) | Tính xác định |
| **Idempotency** | Retry of same call doesn't cause double-execution at gateway | Tính lỗi tương |
| **Ledger** | Persistent log of all calls (prevents retries from duplicating) | Sổ cái |
| **RC** | Reality Contract (business logic spec) | Hợp đồng thực tế |
| **RC-T** | RC Transport profile (protocol, security, timeout, fee multiplier) | Hồ sơ vận chuyển |

---

## Learning Path by Role

### 👨‍💻 Application Developer

**Goal**: Use RACE in my application

**Reading Order**:
1. Quick Start (above) ← Start here
2. [Examples](x/race-macro-scripting-examples.ail) - Single-hop & multi-hop examples
3. [Concepts](c/race-core-engine-architecture.ail) - Understand idempotency & determinism

**Time**: 1-2 hours

**Outcome**: Can build envelope, dispatch, verify return and handle crashes

---

### 🏗️ RACE Engine Developer

**Goal**: Build/extend RACE internals

**Reading Order**:
1. [Concepts](c/race-core-engine-architecture.ail) - Understand architecture
2. [Implementation Roadmap](MODULES.md) - Module organization & phases
3. [Specifications](r/race-engine-specification.ail) - Detailed API contracts
4. [Examples](x/race-macro-scripting-examples.ail) - Reference usage patterns

**Time**: 3-4 hours

**Outcome**: Can implement components, write tests, ensure determinism

---

### 🔐 Security Auditor

**Goal**: Verify security properties

**Reading Order**:
1. [Concepts - Security Properties](c/race-core-engine-architecture.ail#security-properties-enforced-by-race)
2. [Specifications - Error Handling](r/race-engine-specification.ail#5-error-handling)
3. [Concepts - Ledger Idempotency](c/race-core-engine-architecture.ail#ledger-based-idempotency)
4. [Examples - Policy Enforcement](x/race-macro-scripting-examples.ail#example-5-policy-enforcement-at-build-time)

**Key Security Checks**:
- [ ] No authority expansion possible (narrowing enforced)
- [ ] Signature validation mandatory at gateway
- [ ] Merkle root prevents path tampering
- [ ] Ledger prevents duplicate execution on retry
- [ ] Fee proof validated against accumulated fees

---

### 📊 Operations / DevOps

**Goal**: Deploy, monitor, troubleshoot RACE

**Reading Order**:
1. [Implementation Roadmap - Phase 4](MODULES.md#phase-4-integration--testing-weeks-11-12)
2. [Specifications - Performance & Scaling](r/race-engine-specification.ail#7-performance--scaling)
3. [Examples - Crash Recovery](x/race-macro-scripting-examples.ail#example-3-idempotent-retry-after-crash)

**Key Operational Metrics**:
- Call latency (P50, P95, P99)
- Determinism drift (shadow mode sampling)
- Ledger growth (archive after 90 days)
- Gateway unavailability (circuit breaker)
- Signature failures (potential key compromise)

---

## Next Steps

### For Immediate Use

1. ✅ Review [Concepts](c/race-core-engine-architecture.ail) (30 min)
2. ✅ Walk through [Examples](x/race-macro-scripting-examples.ail) (45 min)
3. ✅ Try single-hop example in your language (Python/Rust)
4. ✅ Integrate into application

### For Implementation

1. ✅ Review [Implementation Roadmap](MODULES.md) (60 min)
2. ✅ Set up repository structure
3. ✅ Start Phase 1 (Core Engine) - Week 1-4
4. ✅ Run determinism test vectors weekly
5. ✅ Deploy to production (Week 12+)

### For Deep Dive

1. ✅ Read complete [Specifications](r/race-engine-specification.ail) (120 min)
2. ✅ Study test coverage requirements
3. ✅ Review performance budgets
4. ✅ Plan architecture review with team

---

## Audit Summary

### ✅ RAC System Review

**Status**: Complete

**RAC Knowledge Base Coverage**:
- ✅ Core architecture (4-layer stack, 3 key secrets)
- ✅ Cryptographic bindings (Ed25519 deterministic)
- ✅ Federation sealing (Merkle path tampering detection)
- ✅ Idempotency formula (deterministic call_id)
- ✅ Gateway state machine (10-state validation)
- ✅ Multi-runtime design (Python/Rust/Wasm/Dart)

**Gap Analysis**: None identified - RAC comprehensive

### ✅ RACE Engine Design

**Status**: Blueprint Complete

**Delivered**:
- ✅ Concepts: 6-component architecture with determinism contract
- ✅ Examples: 5 complete scenarios (single, multi-hop, crash recovery, testing, policy)
- ✅ Specifications: 8 sections covering all aspects
- ✅ Implementation Roadmap: 4-phase plan with module hierarchy
- ✅ Success Criteria: Functional, performance, determinism, documentation

**Next Phase**: Implementation (Ready to Start)

---

## Document Information

**Created**: Era 5, 2026  
**Status**: Specification Complete  
**Version**: 1.0  
**Locale**: English (Core) + Vietnamese (Locale/Comments)  
**Format**: Hybrid Markdown + YAML  

**Files in This Collection**:
- `c/race-core-engine-architecture.ail` (Concepts)
- `x/race-macro-scripting-examples.ail` (Examples)
- `r/race-engine-specification.ail` (Reference)
- `MODULES.md` (Implementation Roadmap)
- `README.md` (This File)

**Total Content**: ~40,000 words across 5 files

---

**For Questions or Contributions**: Contact RACE Engine Team  
**For Security Issues**: security@race-engine.internal
