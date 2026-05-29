---
id: AIL://hace.k.engine.me.race.modules-roadmap.v1
intent: DOCUMENT_MODULES
status: REFERENCE
locale: vi-85
lang_core: en
version: 1.0.0
title:
  en: "RACE Engine - Module Organization"
  vi: "Tổ chức module RACE Engine"
---

# RACE Engine - Implementation Modules & Roadmap

This module tree implements the COMET layer (RAC/RAB/RAM/RAX) inside RACE:
- RAC: `core/envelope/*` + `types/envelope.rs`
- RAB: `core/envelope/authority_binder.rs`
- RAM: `core/envelope/federation_planner.rs` (routing inputs) + resolver backends
- RAX: `core/dispatch/*` carriers + adapter bindings

## Module Hierarchy

```
race/
├── core/
│   ├── orchestrator/
│   │   ├── macro_parser.rs      (YAML DSL parser)
│   │   ├── macro_executor.rs    (Step execution engine)
│   │   ├── error_handler.rs     (Role: Rollback on failure)
│   │   └── state_machine.rs     (Workflow state tracking)
│   │
│   ├── envelope/
│   │   ├── rc_resolver.rs       (RC spec lookup)
│   │   ├── authority_binder.rs  (Scope narrowing)
│   │   ├── profile_resolver.rs  (RC-T profile → hash)
│   │   ├── federation_planner.rs (Merkle sealing)
│   │   └── encoder.rs           (Canonical byte encoding)
│   │
│   ├── crypto/
│   │   ├── signer.rs            (Ed25519 signing)
│   │   ├── verifier.rs          (Signature verification)
│   │   ├── keyring.rs           (Abstract key custody)
│   │   └── keyring_backends/
│   │       ├── file.rs          (PEM files)
│   │       ├── hsm.rs           (PKCS#11 HSM)
│   │       └── memory.rs        (In-memory, dev only)
│   │
│   ├── dispatch/
│   │   ├── caller.rs            (Send envelope)
│   │   ├── carriers/
│   │   │   ├── mcp.rs           (MCP binding)
│   │   │   ├── http.rs          (HTTP fallback)
│   │   │   ├── grpc.rs          (gRPC carrier)
│   │   │   └── direct.rs        (Raw socket)
│   │   └── timeout_handler.rs   (Retry with backoff)
│   │
│   └── ledger/
│       ├── idempotency.rs       (Outbound/inbound)
│       ├── federation.rs        (Loop prevention)
│       ├── persistence.rs       (WAL + queries)
│       └── gc_policy.rs         (90-day retention)
│
├── types/
│   ├── envelope.rs              (SignedEnvelope struct)
│   ├── errors.rs                (All RACError variants)
│   ├── result.rs                (RACReturn struct)
│   └── call_id.rs               (CallId newtype)
│
├── verify/
│   ├── return_verifier.rs       (Verify return envelope)
│   ├── fee_validator.rs         (Check fee calculations)
│   ├── merkle_validator.rs      (Merkle proof checks)
│   └── determinism_checker.rs   (Runtime divergence detection)
│
└── bindings/
    ├── python/
    │   ├── lib.pyi              (Type stubs)
    │   ├── _race.so             (CPython extension)
    │   └── wrappers.py          (Pythonic API)
    │
    ├── wasm/
    │   ├── lib.ts               (TypeScript types)
    │   ├── race.wasm            (Compiled WASM)
    │   └── bindings.js          (JS wrapper)
    │
    └── dart/
        ├── race.dart            (Dart async API)
        ├── race_verifier.dart   (Return verification only)
        └── platform_channel.go  (Go bridge)

```

## Phase 1: Core Engine (Weeks 1-4)

### 1.1 Type Definitions & Error Handling

**Files**:
- `types/envelope.rs`
- `types/errors.rs`
- `types/call_id.rs`

**Deliverables**:
- [ ] SignedEnvelope struct (all fields)
- [ ] RACReturn struct
- [ ] RACError enum with error codes
- [ ] CallId newtype with Display/Debug

**Test Coverage**: 100% (simple structs)

**Timeline**: Week 1

---

### 1.2 Canonical Encoder

**Files**:
- `core/envelope/encoder.rs`

**Implementation**:

```rust
pub fn encode_envelope(
    call_id: &CallId,
    correlation_id: &[u8; 16],
    rc_hash: &[u8; 32],
    schema_hash: &[u8; 32],
    profile_hash: &[u8; 32],
    federation_flag: bool,
    federation_merkle: Option<&[u8; 32]>,
    authority_bytes: &[u8],
    payload_bytes: &[u8],
) -> Vec<u8> {
    // Byte-level ordering (field-by-field)
    // Matches Python/Wasm output exactly
    // NO floating-point
}
```

**Test Coverage**:
- [ ] Encode simple envelope (no federation)
- [ ] Encode federation envelope
- [ ] Compare output vs Python reference impl
- [ ] Compare output vs test vectors

**Timeline**: Week 1-2

---

### 1.3 Cryptographic Signer

**Files**:
- `core/crypto/signer.rs`
- `core/crypto/keyring.rs`
- `core/crypto/keyring_backends/*`

**Implementation**:

```rust
pub trait Keyring: Send + Sync {
    fn sign(&self, data: &[u8]) -> Result<[u8; 64], SigningError>;
    fn public_key(&self) -> &[u8; 32];
}

// Backend implementations
pub struct FileBasedKeyring { /* ... */ }
pub struct HSMKeyring { /* ... */ }
```

**Test Coverage**:
- [ ] Ed25519 signing (deterministic)
- [ ] File-based keyring (load PEM)
- [ ] HSM keyring (PKCS#11)
- [ ] Signature verification

**Timeline**: Week 2-3

---

### 1.4 RC Resolver & Authority Binder

**Files**:
- `core/envelope/rc_resolver.rs`
- `core/envelope/authority_binder.rs`

**Implementation**:

```rust
pub struct RCResolver {
    cache: Arc<DashMap<String, RCSpec>>,
}

pub struct AuthorityBinder;

impl AuthorityBinder {
    pub fn bind_authority(
        actor_authority: &Scope,
        requested_scope: &Scope,
    ) -> Result<Vec<u8>, AuthorityError> {
        // Validate narrowing (not expansion)
        // Serialize to canonical bytes
    }
}
```

**Test Coverage**:
- [ ] RC lookup and caching
- [ ] Authority narrowing validation
- [ ] Authority expansion rejection
- [ ] Deterministic serialization

**Timeline**: Week 2-3

---

### 1.5 Federation Planner & Merkle Sealing

**Files**:
- `core/envelope/federation_planner.rs`

**Implementation**:

```rust
pub struct FederationPlanner;

impl FederationPlanner {
    pub fn plan_route(
        target_actor: &ActorId,
        rc_id: &RcId,
    ) -> Result<FederationPath, RoutingError> {
        // Compute gateway hops
        // Build Merkle tree
        // Seal with merkle root
    }

    pub fn compute_fees(
        path: &FederationPath,
        rc_t_profile: &Profile,
        priority: f64,
    ) -> Result<u64, FeeError> {
        // Accumulate fees deterministically
        // Use fixed-point arithmetic (no float)
    }
}
```

**Test Coverage**:
- [ ] Routing algorithm
- [ ] Merkle tree construction
- [ ] Fee computation (deterministic)
- [ ] Merkle root validation

**Timeline**: Week 3-4

---

### 1.6 Ledger System

**Files**:
- `core/ledger/idempotency.rs`
- `core/ledger/persistence.rs`
- `core/ledger/gc_policy.rs`

**Databases**:
- PostgreSQL (production)
- SQLite (testing/embedded)

**Schemas**:

```sql
-- Outbound ledger
CREATE TABLE race_outbound_ledger (
    actor_id TEXT NOT NULL,
    call_id BYTEA NOT NULL,
    correlation_id BYTEA,
    status TEXT,  -- PENDING|COMMITTED|REJECTED
    timestamp TIMESTAMP,
    result_hash BYTEA,
    cumulative_fee BIGINT,
    error_message TEXT,
    PRIMARY KEY (actor_id, call_id)
);

-- Inbound ledger
CREATE TABLE race_inbound_ledger (
    to_actor TEXT NOT NULL,
    call_id BYTEA NOT NULL,
    from_actor TEXT,
    result_hash BYTEA,
    cumulative_fee BIGINT,
    timestamp TIMESTAMP,
    merkle_root BYTEA,
    PRIMARY KEY (to_actor, call_id)
);

-- Federation ledger
CREATE TABLE race_federation_ledger (
    call_id BYTEA NOT NULL,
    next_gateway_id TEXT NOT NULL,
    merkle_root BYTEA,
    verified BOOLEAN,
    timestamp TIMESTAMP,
    PRIMARY KEY (call_id, next_gateway_id)
);
```

**Test Coverage**:
- [ ] Write-ahead log (crash recovery)
- [ ] ACID transactions
- [ ] Duplicate detection
- [ ] GC policy (90-day retention)
- [ ] Archive to cold storage

**Timeline**: Week 3-4

---

## Phase 2: Call Dispatch & Verification (Weeks 5-7)

### 2.1 Call Dispatcher with Timeouts

**Files**:
- `core/dispatch/caller.rs`
- `core/dispatch/carriers/mcp.rs`

**Implementation**:

```rust
pub struct CallDispatcher {
    carrier: Arc<dyn Carrier>,
    timeout_policy: TimeoutPolicy,
}

impl CallDispatcher {
    pub async fn dispatch(
        &self,
        envelope: &SignedEnvelope,
        timeout_ms: u64,
    ) -> Result<RACReturn, DispatchError> {
        // Send via carrier (MCP)
        // Handle timeout with exponential backoff
        // Return envelope
    }
}
```

**Test Coverage**:
- [ ] MCP carrier binding
- [ ] Timeout handling
- [ ] Retry with backoff
- [ ] Network error handling

**Timeline**: Week 5-6

---

### 2.2 Return Verifier

**Files**:
- `core/verify/return_verifier.rs`
- `core/verify/fee_validator.rs`
- `core/verify/merkle_validator.rs`

**Implementation**:

```rust
pub struct ReturnVerifier;

impl ReturnVerifier {
    pub fn verify(
        return_envelope: &RACReturn,
        call_id: &CallId,
        expected_merkle_root: Option<&[u8; 32]>,
    ) -> Result<VerificationResult, VerifyError> {
        // Check signature
        // Check call_id match
        // Check merkle root (if federation)
        // Check fee proof
        // Check hop count
    }
}
```

**Test Coverage**:
- [ ] Signature verification
- [ ] Field validation
- [ ] Merkle proof validation
- [ ] Fee proof validation
- [ ] Error detection

**Timeline**: Week 6-7

---

### 2.3 Determinism Checker

**Files**:
- `core/verify/determinism_checker.rs`

**Implementation**:

```rust
pub struct DeterminismChecker;

impl DeterminismChecker {
    pub fn validate_test_vectors(
        test_vectors: &[TestVector],
    ) -> Result<DeterminismReport, CheckError> {
        // Execute each test vector
        // Compare Python/Rust output
        // Report divergences
    }

    pub fn shadow_validate(&self, envelope: &SignedEnvelope) {
        // In production: random sampling
        // Compute twice, compare results
        // Log any divergence
    }
}
```

**Test Coverage**:
- [ ] Cross-runtime validation
- [ ] Test vector execution
- [ ] Divergence detection
- [ ] Monitoring integration

**Timeline**: Week 7

---

## Phase 3: Python & Wasm Bindings (Weeks 8-10)

### 3.1 Python Bindings

**Files**:
- `bindings/python/_race.pyx` (Cython)
- `bindings/python/race/__init__.py`

**API**:

```python
from race import RACEngine

engine = RACEngine(
    keyring="hsm://...",
    ledger_uri="postgresql://..."
)

envelope = engine.build_envelope(
    actor_id="...",
    scope="...",
    rc_id="...",
    intent={...}
)

return_envelope = engine.dispatch(envelope, timeout_ms=5000)
```

**Test Coverage**:
- [ ] Cython binding layer
- [ ] Python API wrapper
- [ ] Determinism test vectors
- [ ] Integration tests

**Timeline**: Week 8-9

---

### 3.2 WebAssembly Bindings

**Files**:
- `bindings/wasm/src/lib.rs` (wasm-pack)
- `bindings/wasm/race.js` (JavaScript wrapper)

**API**:

```javascript
const race = await wasm_bindgen(wasmBuffer);

const envelope = race.buildEnvelope({
    actor_id: "...",
    scope: "...",
    rc_id: "...",
    intent: {...}
});

const verified = race.verifyReturn(
    returnBytes,
    callId,
    expectedMerkleRoot
);
```

**Test Coverage**:
- [ ] Wasm compilation (wasm-pack)
- [ ] JavaScript bindings
- [ ] Browser testing
- [ ] Determinism validation

**Timeline**: Week 9-10

---

## Phase 4: Integration & Testing (Weeks 11-12)

### 4.1 End-to-End Integration

**Scenarios**:
- [ ] Single-hop payment approval
- [ ] Multi-hop federation call
- [ ] Idempotent retry after crash
- [ ] Error handling (policy violation, timeout)

**Test Harness**:
- Local RAC server (mock)
- Local RAC gateway (mock)
- RACE engine
- Determinism validator

**Timeline**: Week 11

---

### 4.2 Load & Chaos Testing

**Load Testing**:
- [ ] 1000 calls/sec single machine
- [ ] Determinism at scale (10,000 concurrent)
- [ ] Ledger performance (PostgreSQL)

**Chaos Testing**:
- [ ] Network partition
- [ ] Gateway timeout
- [ ] Server crash + restart
- [ ] Concurrent duplicate calls

**Timeline**: Week 11-12

---

### 4.3 Documentation & Deployment

**Deliverables**:
- [ ] API reference (auto-generated from code)
- [ ] Deployment guide (Docker, K8s)
- [ ] Troubleshooting runbook
- [ ] Performance tuning guide
- [ ] Security audit checklist

**Timeline**: Week 12

---

## Success Criteria

```yaml
Functional:
  - All 6 components implemented
  - All APIs working (Rust/Python/Wasm)
  - > 80% unit test coverage
  - All determinism tests passing

Performance:
  - Single hop: < 100ms P95
  - Multi-hop: < 200ms P95
  - 1000 calls/sec throughput
  - Ledger: < 5ms write latency

Determinism:
  - > 100 test vectors covering all paths
  - Cross-runtime validation (Python/Rust/Wasm)
  - CI/CD blocks merge on divergence
  - Shadow monitoring active in production

Documentation:
  - Complete API reference
  - 5+ examples with explanation
  - Deployment runbooks
  - Troubleshooting guide
```

---

## Implementation Notes

### Rust Edition & Dependencies

```toml
[package]
edition = "2021"
name = "race"
version = "1.0.0"

[dependencies]
tokio = { version = "1.40", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
ed25519-dalek = "2.1"
sha2 = "0.10"
postgres = "0.19"
async-trait = "0.1"
dashmap = "5.5"
tracing = "0.1"
```

### Python Support

- Python 3.9+
- Use Cython for performance-critical paths
- PyO3 as alternative to Cython (for newer projects)

### Wasm Constraints

- No filesystem access (no keyring files)
- No system time (for determinism)
- No unbounded allocations
- File size target: < 1MB (gzipped)

### Testing Infrastructure

```
├── tests/
│   ├── unit/                (Component tests)
│   ├── integration/         (End-to-end)
│   ├── determinism/         (Cross-runtime validation)
│   ├── performance/         (Load testing)
│   ├── chaos/               (Failure scenarios)
│   └── fixtures/
│       ├── test_vectors/    (JSON test vectors)
│       └── mock_servers/    (Mock RAC server/gateway)
```

---

**Roadmap Status**: Complete  
**Last Updated**: Era 5, 2026  
**Estimated Delivery**: Week 12 (accelerated with parallel teams)
