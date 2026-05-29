# RAC Engine Infrastructure - Module Overview

This document provides a guide to the Rust implementation modules for RAC engine infrastructure.

## Module Hierarchy

```
rac_engine_infra_io
├── types/
│   └── Core trait definitions (RacEnvelope, Authority, RacActor, etc.)
│       Imported from ../../../topics/rac/types-interfaces.md
│
├── transport/
│   ├── mod.rs - Transport trait definitions
│   ├── mcp_transport.rs - ProductionMcpTransport implementation
│   └── mock.rs - MockMcpTransport for testing
│
├── serialization/
│   ├── mod.rs - Serialization trait definitions
│   ├── base64_serializer.rs - ConcreteRacSerializer (base64)
│   └── bincode_serializer.rs - Alternative binary serialization
│
├── gateway/
│   ├── mod.rs - RacGateway trait and error types
│   ├── concrete.rs - ConcreteRacGateway implementation
│   ├── validators.rs - Extracted validation logic (testable)
│   ├── ledger.rs - In-memory ledger implementation
│   └── state_machine.rs - Full 10-state FSM implementation
│
└── adapter/
    ├── mod.rs - RacOverMcpAdapter trait and error types
    └── mcp_rac_adapter.rs - ConcreteRacAdapter implementation
```

## Key Implementation Points

### 1. Transport Layer (`transport/`)

**Purpose**: Provide MCP carrier-only transport

**Key Types**:
```rust
pub trait McpTransport {
    async fn send(&self, message: Arc<dyn McpMessage>) -> Result<TransportAck, TransportError>;
    async fn receive(&self, timeout: Duration) -> Result<Arc<dyn McpMessage>, TransportError>;
}

pub struct ProductionMcpTransport { ... }
```

**Responsibilities**:
- Connection pooling to remote gateways
- Message serialization (carrier-level, not RAC-level)
- ACK acknowledgment handling
- Timeout management
- Retry logic (soft failures)

**NOT Responsible For**:
- RAC validation (opaque to transport)
- Authority checking
- Signature verification

### 2. Serialization Layer (`serialization/`)

**Purpose**: Opaque base64 encoding/decoding of RAC envelopes

**Key Types**:
```rust
pub trait RacSerializer {
    fn serialize(&self, envelope: Arc<dyn RacEnvelope>) -> Result<String, SerializationError>;
    fn deserialize(&self, data: &[u8]) -> Result<Arc<dyn RacEnvelope>, SerializationError>;
}

pub struct ConcreteRacSerializer { ... }
```

**Invariant**:
```
deserialize(serialize(envelope)) ≡ envelope  (bit-for-bit identical)
```

**Valid Serialization Methods**:
1. **Base64** (default): Binary → base64 string
2. **Bincode**: Rust binary serialization
3. **Protobuf**: Language-neutral (future)

**NOT Responsible For**:
- RAC validation
- Authority interpretation
- Call execution

### 3. Gateway Layer (`gateway/`)

**Purpose**: Full RAC validation + execution

**Key Types**:
```rust
pub trait RacGateway {
    async fn validate_and_execute(&self, envelope: Arc<dyn RacEnvelope>) 
        -> Result<CallResult, GatewayError>;
}

pub struct ConcreteRacGateway { ... }
```

**State Machine** (10 states from state-machine.md):
1. IDLE
2. RECEIVED (replay detection)
3. SIGNATURE_VERIFIED (RC-T validation)
4. RC_T_VALIDATED (immutability check)
5. AUTHORITY_CHECKED (narrowing verification)
6. PATH_SEALED (Merkle root)
7. FEE_COMPUTED (deterministic fees)
8. ROUTE_DECISION (forward or execute?)
9. DELIVERING/FORWARDING (call in transit)
10. COMMITTED (ledger recorded)

**Guard Functions** (extracted to `validators.rs`):
```rust
pub fn validate_authority_narrowing(current, inherited) -> bool;
pub fn verify_signature(envelope, public_key) -> bool;
pub fn compute_merkle_root(path, fee) -> Vec<u8>;
```

**Ledger** (in `ledger.rs`):
```rust
pub trait Ledger {
    fn contains_call(&self, call_id: &CallId) -> bool;  // Replay detection
    fn record_call(...) -> Result<(), LedgerError>;      // Persistent record
}
```

### 4. Adapter Layer (`adapter/`)

**Purpose**: Connect RAC and MCP domains

**Key Types**:
```rust
pub struct ConcreteRacAdapter<T: McpTransport, S: RacSerializer> { ... }
```

**Responsibilities**:
1. on **send**: serialize RAC envelope → wrap in MCP message → forward to transport
2. on **receive**: unwrap MCP message → deserialize RAC envelope → return to gateway

**NOT Responsible For**:
- Validation
- Authority enforcement
- Tool execution
- Call logic

## Integration Points

### Actor → Gateway → Adapter → Network

```
Actor Code:
  call_envelope = RacEnvelope::new(...);
  gateway.validate_and_execute(call_envelope).await?;
           │
           ├─→ [SIGNATURE_VERIFIED] - verify RC-T
           ├─→ [AUTHORITY_CHECKED] - validate narrowing
           ├─→ [PATH_SEALED] - compute Merkle
           ├─→ [FEE_COMPUTED] - deterministic fee
           ├─→ [ROUTE_DECISION] - forward or execute?
           │
           └─→ if forward:
               adapter.send_call(envelope, next_gateway).await?;
                   │
                   ├─→ serialize(envelope) → base64
                   ├─→ wrap in MCP message
                   └─→ transport.send(message).await
           │
           └─→ if execute:
               actor.execute(envelope).await?;
               ledger.record_call(...)?;
```

## Testing Strategy

### Unit Tests (Per-Function)

Located in each module:

```rust
// gateway/validators.rs
#[test]
fn test_authority_narrowing_valid() { ... }

#[test]
fn test_authority_expansion_rejected() { ... }

// serialization/base64_serializer.rs
#[test]
fn test_serialization_round_trip() { ... }
```

### Integration Tests

Located in `tests/integration.rs`:

```rust
#[tokio::test]
async fn test_end_to_end_rac_call() {
    let gateway = ConcreteRacGateway::new(...);
    let adapter = ConcreteRacAdapter::new(...);
    let transport = MockMcpTransport::new(...);
    
    // Full flow test
}
```

### Mock Components

In `mod.rs` files and `**/mock.rs`:

```rust
pub struct MockMcpTransport { ... }
pub struct MockRacActor { ... }
pub struct MockLedger { ... }
```

## Async/Concurrency Model

### Per-Call-ID Serialization

```rust
// Gateway processes multiple calls concurrently
// but each call_id executes single-threaded

loop {
  let envelope = adapter.receive_call(...).await?;
  let call_id = envelope.call_id();
  
  // Dispatch to call-id specific queue
  call_queue[call_id].enqueue(envelope);
}

// Each queue processes in FIFO order, single-threaded
// Different call_ids can execute in parallel
```

### Lock Strategy

Use `parking_lot::RwLock` for ledger (high contention):

```rust
pub struct Ledger {
    entries: RwLock<HashMap<CallId, LedgerEntry>>,
}

// Contains check: read-locked (fast)
ledger.contains_call(&call_id);

// Record: write-locked (exclusive)
ledger.record_call(...);
```

## Building & Running

### Build

```bash
# Debug
cargo build

# Release (optimized)
cargo build --release

# With features
cargo build --features http
```

### Test

```bash
# All tests
cargo test

# Specific module
cargo test gateway::

# With logs
RUST_LOG=debug cargo test
```

### Run Binary

```bash
# Requires "bin" feature
cargo run --features bin --bin rac-gateway
```

## Performance Targets

| Operation | Target | Status |
|-----------|--------|--------|
| Signature verify | < 10ms | TBD |
| Authority check | < 1ms | TBD |
| Merkle root | < 2ms | TBD |
| Fee compute | < 1ms | TBD |
| Ledger record | < 10ms | TBD |
| Full state machine | < 30ms | TBD |
| Serialization round-trip | < 200µs | TBD |

## Documentation Generation

```bash
cargo doc --open
```

Generates docs for all public types and traits.

## References

See parent documentation structure:

- [RAC System Architecture](../../../topics/rac/architecture.md)
- [State Machine Specification v1.0](../../../topics/rac/state-machine.md)
- [RAC-over-MCP Adapter Design](../../../topics/rac/adapter-design.md)
- [Core Types & Interfaces](../../../topics/rac/types-interfaces.md)
