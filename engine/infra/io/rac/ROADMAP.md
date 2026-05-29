# RAC Implementation Roadmap

**Status**: Planning  
**Priority**: P0 (Core Infrastructure)  
**Timeline**: Era 5 development cycle

---

## Phase 1: Core Types & Traits (Week 1-2)

### Deliverables
- [ ] `types/mod.rs` - Core trait definitions
- [ ] `types/authority.rs` - Authority trait + Scope enum
- [ ] `types/envelope.rs` - RacEnvelope trait + ConcreteRacEnvelope
- [ ] `types/actor.rs` - RacActor trait
- [ ] `types/gateway.rs` - RacGateway trait + CallResult
- [ ] Unit tests for all types (70% coverage)

### Key Files
- `types-interfaces.md` (reference)
- `Cargo.toml` dependencies

### Acceptance Criteria
- [x] All trait methods documented with examples
- [x] Concrete implementations compile without warnings
- [x] Unit tests pass (70% code coverage minimum)
- [x] No clippy warnings

---

## Phase 2: Transport Layer (Week 2-3)

### Deliverables
- [ ] `transport/mod.rs` - McpTransport trait + associated types
- [ ] `transport/mcp_transport.rs` - ProductionMcpTransport skeleton
- [ ] `transport/mock.rs` - MockMcpTransport for testing
- [ ] `transport/message.rs` - McpMessage + McpRacFrameMessage

### Key Files
- `adapter-design.md` Section III (reference)

### Implementation Notes
- ProductionMcpTransport should use tokio for async
- Connection pooling with timeout management
- Implement exponential backoff for retries
- Mock transport for unit testing

### Acceptance Criteria
- [ ] MockMcpTransport passes all mock scenarios
- [ ] Send/receive with timeout works correctly
- [ ] ACK acknowledgment mechanism working
- [ ] 80% code coverage for transport module

---

## Phase 3: Serialization Layer (Week 3)

### Deliverables
- [ ] `serialization/mod.rs` - RacSerializer trait
- [ ] `serialization/base64_serializer.rs` - ConcreteRacSerializer
- [ ] Round-trip tests (serialize → deserialize → identical)

### Key Files
- `adapter-design.md` Section II (reference)

### Implementation Notes
- Use `base64` crate for encoding/decoding
- Use `serde_json` for intermediate representation
- Ensure deterministic serialization (no random ordering)
- Test with real RacEnvelope instances

### Acceptance Criteria
- [ ] Round-trip invariant verified: `deserialize(serialize(x)) ≡ x`
- [ ] Base64 encoding/decoding tested with edge cases
- [ ] Empty envelope properly rejected
- [ ] 90% code coverage

---

## Phase 4: Ledger & Validators (Week 3-4)

### Deliverables
- [ ] `gateway/ledger.rs` - InMemoryLedger implementation
- [ ] `gateway/validators.rs` - Guard function implementations
- [ ] `ledger.rs` tests with replay detection

### Key Components

#### Ledger
```rust
pub trait Ledger: Send + Sync {
    fn contains_call(&self, call_id: &CallId) -> bool;
    fn record_call(...) -> Result<(), LedgerError>;
    fn get_call(&self, call_id: &CallId) -> Option<LedgerEntry>;
}
```

#### Validators
- `validate_authority_narrowing()` - scope reduction, source_id check
- `verify_signature()` - envelope signature verification (canonical bytes)
- `compute_merkle_root()` - Merkle sealing
- `compute_fee()` - Deterministic fee calculation

### Key Files
- `state-machine.md` "Guard Functions" section (reference)
- `types-interfaces.md` "Authority System" (reference)

### Testing Focus
- Replay detection (same call_id twice → rejected)
- Authority expansion detection
- Scope ordering validation
- Merkle determinism (same input → same root)

### Acceptance Criteria
- [ ] Replay detection catches 100% of duplicates
- [ ] Authority narrowing validates correctly
- [ ] Merkle root deterministic
- [ ] Fee computation validated
- [ ] 95% code coverage

---

## Phase 5: Gateway State Machine (Week 4-5)

### Deliverables
- [ ] `gateway/state_machine.rs` - Full 10-state FSM
- [ ] State transition guards (all 10 states)
- [ ] Error handling (hard fails vs soft fails)
- [ ] WAL (Write-Ahead Log) for crash recovery

### State Implementation Checklist

- [ ] **IDLE** - Initial state
  - [ ] `entry_action()` - Reset state
  - [ ] Guard: none (initial)
  - [ ] Transit: → RECEIVED

- [ ] **RECEIVED** - Call envelope received
  - [ ] Entry: Store envelope, extract call_id
  - [ ] Guard: `envelope_not_empty()`, `call_id_valid()`, `call_id_is_new()`
  - [ ] Exit: Guards pass
  - [ ] Transit: → SIGNATURE_VERIFIED

- [ ] **SIGNATURE_VERIFIED** - RC-T verified
  - [ ] Guard: `signature_valid()`, `signature_covers_all_fields()`  
  - [ ] Exit: Signature cryptographically valid
  - [ ] Transit: → RC_T_VALIDATED

- [ ] **RC_T_VALIDATED** - RC-T immutability locked
  - [ ] Guard: `rc_t_locked()`, `rc_t_unchanged()`
  - [ ] Exit: RC-T immutable for rest of execution
  - [ ] Transit: → AUTHORITY_CHECKED

- [ ] **AUTHORITY_CHECKED** - Authority narrowing verified
  - [ ] Guard: `authority_narrowing_valid()`, `source_id_unchanged()`, `scope_reduction_valid()`
  - [ ] Exit: Monotonic authority narrowing guaranteed
  - [ ] Transit: → PATH_SEALED

- [ ] **PATH_SEALED** - Merkle sealing done
  - [ ] Guard: `path_not_empty()`, `merkle_computation_deterministic()`
  - [ ] Entry: Compute and record merkle_root
  - [ ] Exit: Path immutable, merkle_root WAL'd
  - [ ] Transit: → FEE_COMPUTED

- [ ] **FEE_COMPUTED** - Fee deterministically computed
  - [ ] Guard: `fee_computation_deterministic()`, `fee_in_bounds()`
  - [ ] Entry: Compute fee, check bounds
  - [ ] Exit: Fee validated
  - [ ] Transit: → ROUTE_DECISION

- [ ] **ROUTE_DECISION** - Routing decision made
  - [ ] Guard: `route_path_valid()`, `destination_accessible()`
  - [ ] Entry: Determine forward or execute
  - [ ] Exit: Next hop identified
  - [ ] Transit: → DELIVERING

- [ ] **DELIVERING/FORWARDING** - Call in transit or executing
  - [ ] Guard: `envelope_not_modified()`, `transport_ready()`, `call_idempotent()`
  - [ ] Entry: Serialize/send OR execute locally
  - [ ] Exit: Call delivered/executed
  - [ ] Transit: → COMMITTED or IDLE (on failure)

- [ ] **COMMITTED** - Call recorded in ledger
  - [ ] Guard: `ledger_write_successful()`
  - [ ] Entry: WAL fsync, metrics update
  - [ ] Exit: Persistent ledger entry
  - [ ] Transit: → IDLE

### WAL (Write-Ahead Log)
- [ ] Implement WAL for all state transitions
- [ ] Fsync before state change execution
- [ ] Crash recovery test (recover from each state)
- [ ] Idempotency verification

### Key Files
- `state-machine.md` (complete reference)

### Testing Strategy
- [ ] Unit test each state transition independently
- [ ] Integration test happy path (all 10 states)
- [ ] Integration test replay detection
- [ ] Integration test authority expansion rejection
- [ ] Crash recovery test (simulate panic at each state)
- [ ] Error handling test (hard vs soft failures)

### Acceptance Criteria
- [ ] All 10 states implemented
- [ ] All guard functions working
- [ ] 100% of guard functions tested
- [ ] Crash recovery tested for all states
- [ ] 95%+ code coverage
- [ ] No unsafe code (except for well-justified atomic operations)

---

## Phase 6: Concrete Gateway (Week 5)

### Deliverables
- [ ] `gateway/concrete.rs` - ConcreteRacGateway implementation
- [ ] Integration with state machine
- [ ] Integration with ledger
- [ ] Integration with transport adapter

### Implementation Pattern
```rust
pub struct ConcreteRacGateway {
    id: String,
    state_machine: Arc<RacStateMachine>,
    ledger: Arc<dyn Ledger>,
    transport: Arc<dyn McpTransport>,
    actors: Arc<HashMap<String, Arc<dyn RacActor>>>,
}

#[async_trait]
impl RacGateway for ConcreteRacGateway {
    async fn validate_and_execute(&self, envelope) -> Result<CallResult> {
        // Delegate to state machine
        self.state_machine.execute(envelope).await
    }
}
```

### Acceptance Criteria
- [ ] Gateway processes calls end-to-end
- [ ] Calls forwarded correctly to next gateway
- [ ] Calls executed locally with correct actor
- [ ] Ledger recorded for all successful calls
- [ ] Error handling for all failure modes

---

## Phase 7: Adapter Layer (Week 6)

### Deliverables
- [ ] `adapter/mod.rs` - RacOverMcpAdapter trait
- [ ] `adapter/mcp_rac_adapter.rs` - ConcreteRacAdapter
- [ ] Integration with serializer + transport

### Implementation
```rust
pub struct ConcreteRacAdapter<T: McpTransport, S: RacSerializer> {
    transport: Arc<T>,
    serializer: Arc<S>,
    gateway_id: String,
}

impl ConcreteRacAdapter {
    async fn send_call(&self, envelope, destination) -> Result<TransportAck> {
        // 1. serialize
        // 2. wrap in MCP message
        // 3. send via transport
    }
    
    async fn receive_call(&self, timeout) -> Result<Arc<dyn RacEnvelope>> {
        // 1. receive from transport
        // 2. unwrap MCP message
        // 3. deserialize
    }
}
```

### Acceptance Criteria
- [ ] Send: Envelope → MCP message → network
- [ ] Receive: Network → MCP message → Envelope
- [ ] Envelope unchanged (bit-for-bit identical)
- [ ] Error handling for network failures
- [ ] Timeout handling

---

## Phase 8: Integration Testing (Week 6-7)

### Test Scenarios

1. **Single-Hop Call**
   - [ ] Actor A calls Gateway A
   - [ ] Gateway A executes locally
   - [ ] Result returned to Actor A

2. **Two-Hop Federation**
   - [ ] Actor A (Domain 1) calls Gateway A
   - [ ] Gateway A forwards to Gateway B (Domain 2)
   - [ ] Gateway B executes with Actor B
   - [ ] Result flows back to Actor A

3. **Three-Hop Federation**
   - [ ] Domain 1 → Domain 2 → Domain 3
   - [ ] Authority narrows at each hop
   - [ ] Merkle root verified at each hop
   - [ ] Fees accumulated correctly

4. **Replay Detection**
   - [ ] Same call_id sent twice
   - [ ] Second attempt rejected with ReplayDetected error

5. **Authority Expansion Attack**
   - [ ] Call tries to expand authority at hop 2
   - [ ] Gateway rejects with AuthorityExpansion error

6. **Crash Recovery**
   - [ ] Kill process at each state
   - [ ] Restart and recover from WAL
   - [ ] Verify ledger consistency

### Integration Test File
- [ ] `tests/integration.rs` - Full end-to-end scenarios

### Acceptance Criteria
- [ ] All 6 scenarios passing
- [ ] No data loss on crash
- [ ] Deterministic behavior (same input → same result)

---

## Phase 9: Documentation & Benchmarks (Week 7-8)

### Deliverables
- [ ] Code documentation (rustdoc)
- [ ] Integration guide for other teams
- [ ] Benchmark results (latency, throughput)
- [ ] Performance regression tests

### Benchmarks
```rust
// benches/gateway_benchmarks.rs
#[bench]
fn bench_state_machine_full_path(b: &mut Bencher) { ... }

#[bench]
fn bench_signature_verify(b: &mut Bencher) { ... }

#[bench]
fn bench_fee_computation(b: &mut Bencher) { ... }
```

### Documentation
- [ ] README.md with usage examples
- [ ] API documentation (cargo doc)
- [ ] Architecture diagram (ASCII)
- [ ] Integration examples

### Acceptance Criteria
- [ ] cargo doc passes without warnings
- [ ] All public items documented
- [ ] Benchmark results captured
- [ ] README provides quick-start guide

---

## Dependency Management

### Core Dependencies
```toml
tokio = "1.35"          # Async runtime
async-trait = "0.1"     # Async traits
uuid = "1.10"           # Call IDs
serde = "1.0"           # Serialization
serde_json = "1.0"      # JSON serialization
```

### Cryptography
```toml
sha2 = "0.10"           # Hash computation
ed25519-dalek = "2.1"   # Signature verification
```

### Testing
```toml
tokio-test = "0.4"      # Async test utilities
mockall = "0.12"        # Mock generation
```

### No External Unsafe Code
- All unsafe code should be:
  - Clearly justified in comments
  - Minimized (prefer safe alternatives)
  - Thoroughly tested
  - Reviewed by at least 2 engineers

---

## Review Checklist (Per Phase)

Before phase sign-off:

- [ ] Code compiles without warnings
- [ ] All tests pass (unit + integration)
- [ ] Code coverage ≥ 85%
- [ ] No clippy warnings
- [ ] Documentation complete
- [ ] Performance benchmarks captured
- [ ] No unsafe code (or justified)
- [ ] Peer review completed (2 reviewers minimum)

---

## Deployment

### Build Artifacts
```bash
# Static binary for production
cargo build --release --target x86_64-unknown-linux-gnu

# With optimizations
RUSTFLAGS="-C link-time-optimization=true -C target-cpu=native" \
  cargo build --release
```

### Rolling Out
- [ ] Run in parallel with existing system (canary)
- [ ] Monitor error rates (target: < 0.1%)
- [ ] Monitor latency (target: < 30ms p99)
- [ ] Full cutover after 1 week validation

---

## Success Metrics

| Metric | Target | Actual |
|--------|--------|--------|
| Code Coverage | ≥ 85% | TBD |
| Test Count | ≥ 150 | TBD |
| Latency (p99) | < 30ms | TBD |
| Throughput | > 1000 calls/sec | TBD |
| Error Rate | < 0.1% | TBD |
| Replay Detection | 100% | TBD |
| Authority Validation | 100% | TBD |
| Crash Recovery | 100% | TBD |

---

## References

- [State Machine Specification](../../../topics/rac/state-machine.md)
- [RAC-over-MCP Adapter Design](../../../topics/rac/adapter-design.md)
- [Core Types & Interfaces](../../../topics/rac/types-interfaces.md)
- [Modules Overview](MODULES.md)
