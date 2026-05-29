# RAC System Architecture

## System Overview

```
┌─────────────────────────────────────────────────────────────┐
│  Actor Domain 1                  Domain 2        Domain N  │
│  ┌──────────┐              ┌──────────┐        ┌─────────┐ │
│  │  Actors  │              │ Actors   │   ...  │ Actors  │ │
│  └────┬─────┘              └────┬─────┘        └────┬────┘ │
│       │ RAC Call              │                     │       │
│       ↓                       ↓                     ↓       │
│  ┌──────────┐          ┌──────────────┐      ┌──────────┐  │
│  │RAC Server│          │  RAC Server  │      │RAC Server│  │
│  └────┬─────┘          └────┬─────────┘      └────┬─────┘  │
│       │                     │                     │        │
│       └─────────┬───────────┴──────────┬─────────┘        │
│                 │                       │                 │
│      ┌──────────▼──────────┐  ┌────────▼──────────┐       │
│      │ RAC-over-MCP Adapter│  │  RAC-over-MCP     │       │
│      │ (Serializer)        │  │  Adapter(Deserial)│       │
│      └──────────┬──────────┘  └────────┬──────────┘       │
│                 │                       │                 │
└─────────────────┼───────────────────────┼─────────────────┘
                  │                       │
              (MCP Channel - Carrier Only)
                  │                       │
┌─────────────────┼───────────────────────┼─────────────────┐
│      ┌──────────▼──────────┐  ┌────────▼──────────┐       │
│      │ RAC-over-MCP Adapter│  │  RAC-over-MCP     │       │
│      │ (Deserializer)      │  │  Adapter(Serializ)│       │
│      └──────────┬──────────┘  └────────┬──────────┘       │
│                 │                       │                 │
│       ┌─────────▼────────────────┬─────▼────────┐        │
│       │   RAC Gateway(s)         │ RAC Gateway  │        │
│       │   - Validation           │ - Ledger     │        │
│       │   - Authority Narrowing  │ - Fee Billing│        │
│       │   - Route Sealing        └──────────────┘        │
│       └───────────────────────────────────────────┘        │
│                     Ledger Layer                          │
└──────────────────────────────────────────────────────────┘
```

## Architectural Principles

### 1. Opaque Envelope Transport
- RAC envelope is an opaque blob (base64 serialized)
- Only the RAC Gateway validates and processes the envelope
- MCP Channel is 100% carrier-only (cannot inspect/modify content)
- Adapter is pure serialization/deserialization layer

### 2. Authority Narrowing (Monotonic Only)
Each gateway in the federation path:
- **Validates** inherited authority from previous hop
- **May narrow** authority (reduce scope)
- **Cannot expand** authority (security invariant)
- **Cannot bypass** authorization checks

Example:
```
Domain A (Authority: SourceID=100, scope=global)
    ↓ [Gateway A validates and narrows]
Domain B (Authority: SourceID=100, scope=regional)
    ↓ [Gateway B validates and narrows]
Domain C (Authority: SourceID=100, scope=local)
```

### 3. Zero-Trust Validation
Each gateway independently validates:
- **Signature**: canonical envelope signature (over canonical bytes)
- **Immutability**: canonical envelope bytes unchanged since signing/first validation
- **Authority**: Current actor has narrowed authority
- **Path**: Merkle root proves no tampering
- **Fees**: Deterministic accumulation matches ledger

No trust transitivity across hops.

### 4. Deterministic Routing
- Route path sealed with Merkle root after authority check
- Fee computation deterministic (no conditional fees)
- No dynamic re-routing or alternative paths
- Failures deterministic and reproducible

## Component Roles

### RAC Server
- Receives actor calls
- Creates RAC envelope with call ID, signature, authority
- Initiates federation path
- Manages call lifecycle

### RAC-over-MCP Adapter
- **Sender side**: Serializes RAC envelope to base64, wraps in MCP message
- **Receiver side**: Unwraps MCP message, deserializes envelope
- **Key constraint**: Never inspects or modifies envelope content
- **Error handling**: Network-level only (no RAC validation)

### MCP Channel
- Pure message transport layer
- Cannot inspect RAC content
- Cannot enforce RAC rules
- Status: Carrier-only (no logic)

### RAC Gateway
- **Receives** deserialized RAC envelope
- **Validates** signature, immutability, authority, path, fees
- **Executes** call (no execution in adapter)
- **Records** ledger entry
- **Forwards** to next domain or executes locally

## Security Model

### Signature Verification (Canonical Envelope)

The signature is computed over the **canonical envelope bytes** (see `k/topics/rac/r/canonical-envelope-spec.ail`), which include:

- `call_id`, `correlation_id`
- `rc_hash`, `schema_hash`, `profile_hash` (RC-T hash)
- `federation_merkle` commitment when federation is enabled
- `authority_bytes`, `payload_bytes`

Verified before any state transition; any mutation invalidates the signature.

### Authority Validation
```
Authority_Check(current_authority, narrowed_authority):
  - Verify narrowed ⊆ current
  - Verify SourceID unchanged
  - Verify scope reduction valid
```

### Path Sealing
```
Merkle_Root = HASH(Gateway_1 || Gateway_2 || ... || Gateway_N || FeeAccumulator)
```

- Sealed after authority check
- Prevents path tampering
- Deterministic before dispatch

### Fee Determinism
```
Fee_Total = Sum(FeeBase || (HopCount * FeePerHop) || (DataSize * FeePerByte))
```

- All components deterministic
- No conditional logic
- Verified at each hop
- Ledger order prevents double-counting

## Federation Model

### Multi-Hop Example

```
Actor1 (Domain A)
   │ call_id=deterministic-16-bytes
   │ signature=SIGN(...)
   │ authority=[Global]
   ↓
[RAC Gateway A]
   │ validate signature ✓
   │ validate authority ✓
   │ narrow to [Regional] ✓
   │ seal merkle_root ✓
   │ compute fee ✓
   ↓ RAC-over-MCP Adapter A
   │ serialize to base64
   │ wrap in MCP message
   ↓ MCP Channel (opaque)
   │ (no inspection, no rules)
   ↓ RAC-over-MCP Adapter B
   │ unwrap MCP message
   │ deserialize from base64
   ↓
[RAC Gateway B]
   │ validate signature (same canonical bytes) ✓
   │ validate profile_hash (RC-T) immutable ✓
   │ validate narrowed authority [Regional] ✓
   │ validate merkle_root ✓
   │ narrow to [Local] ✓
   │ compute fee accumulation ✓
   ↓
→ Execute call in Domain B
→ Record ledger entry: call_id, Domain B, Fee=sum

```

## Crash Recovery & Persistence

### Write-Ahead Log (WAL)
- **Ledger-based serialization** per `call_id`
- Each state transition writes to WAL **before** executing
- On crash: Replay WAL to restore state
- Idempotent re-execution safe (RECEIVED state handles duplicates)

### Ledger Schema
```
{
  call_id: [u8; 16], // or UUID wrapper over 16 bytes
  timestamp: i64,
  state: enum { IDLE, RECEIVED, ... , COMMITTED },
  from_gateway: String,
  to_gateway: String,
  authority_after: Authority,
  fee_accumulated: f64,
  merkle_root: Hash,
}
```

## Concurrency Model

### Per-Call-ID Serialization
- Single-threaded execution per `call_id`
- Multiple calls execute concurrently (different call_ids)
- No cross-call race conditions
- Ledger transaction semantics: all-or-nothing per state transition

### Thread Safety
- Actor references: `Arc<dyn RacActor>`
- Gateway references: `Arc<dyn RacGateway>`
- Transport: `Arc<dyn McpTransport>`
- All immutable during execution

---

## Next Steps

See [State Machine Specification](state-machine.md) for detailed state transition guards.

See [RAC-over-MCP Adapter Design](adapter-design.md) for Rust implementation skeleton.
