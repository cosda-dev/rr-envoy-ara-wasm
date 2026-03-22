# RAC Gateway State Machine Specification v1.0

**Status**: Production-Grade  
**Date**: Era 5  
**Invariants**: Zero-Trust, Deterministic, Crash-Recovery Safe

---

## Overview

The RAC Gateway processes incoming calls through a state machine with 10 states. Each state transition enforces cryptographic and semantic guards, ensuring replay prevention, signature validation, and deterministic routing.

```
IDLE 
  ↓ [call received]
RECEIVED
  ↓ [signature validated]
SIGNATURE_VERIFIED
  ↓ [RC-T immutability verified]
RC_T_VALIDATED
  ↓ [authority narrowing verified]
AUTHORITY_CHECKED
  ↓ [merkle path sealed]
PATH_SEALED
  ↓ [fee computation complete]
FEE_COMPUTED
  ↓ [routing decision made]
ROUTE_DECISION
  ↓ [call in transit/delivery]
DELIVERING/FORWARDING
  ↓ [ledger committed]
COMMITTED
```

## State Definitions

### 1. IDLE
- **Preconditions**: Gateway initialized, no pending calls
- **Entry Action**: Initialize gateway, reset per-call state
- **Guard Functions**: None (initial state)
- **Exit Condition**: RAC envelope received
- **Next State**: RECEIVED

### 2. RECEIVED
- **Preconditions**: RAC envelope deserialized from MCP message
- **Entry Action**: 
  - Store envelope in memory
  - Extract call_id, signature, authority (and federation flags/commitments as applicable)
  - Initialize state machine context
- **Guard Functions**:
  - `envelope_not_empty()`: Envelope must be non-null, non-empty
  - `call_id_valid()`: call_id must be a valid 16-byte identifier
  - `call_id_is_new()`: call_id not in ledger (replay detection)
  - `signature_not_null()`: envelope signature present
  - `authority_not_null()`: Authority field populated
- **Exit Condition**: All guards pass
- **Failure Behavior** (hard fail): Write rejection to ledger (side-effect-free), emit error, drop call
- **Next State**: SIGNATURE_VERIFIED

### 3. SIGNATURE_VERIFIED
- **Preconditions**: Envelope received, guards passed
- **Entry Action**:
  - Verify envelope signature against public key
  - Lock RC-T (mark as immutable for rest of execution)
- **Guard Functions**:
  - `signature_valid()`: Cryptographic verification passes
  - `signature_covers_call_id()`: Signature includes call_id
  - `signature_covers_authority()`: Signature includes authority
  - `signature_covers_federation_commitment()`: Signature includes federation Merkle commitment (when enabled)
- **Exit Condition**: Signature cryptographically valid
- **Failure Behavior** (hard fail): Invalid signature → REJECTED, no ledger side-effect
- **Next State**: RC_T_VALIDATED

### 4. RC_T_VALIDATED
- **Preconditions**: Signature verified, RC-T locked
- **Entry Action**:
  - Check RC-T immutability flag set
  - Verify no re-parsing of RC-T possible
  - Lock authority against modification
- **Guard Functions**:
  - `rc_t_locked()`: RC-T immutable flag set
  - `rc_t_unchanged_since_sig()`: RC-T bytes identical to signed bytes
  - `no_re_parse_possible()`: Envelope structure prevents re-parsing
- **Exit Condition**: RC-T immutability guaranteed
- **Failure Behavior** (hard fail): Immutability violated → REJECTED
- **Next State**: AUTHORITY_CHECKED

### 5. AUTHORITY_CHECKED
- **Preconditions**: RC-T locked and verified
- **Entry Action**:
  - Extract current_authority from envelope
  - Extract inherited_authority from parent gateway (if forwarded)
  - Verify narrowing relationship
- **Guard Functions**:
  - `authority_narrowing_valid()`: `narrowed ⊆ inherited` (set inclusion)
  - `source_id_unchanged()`: SourceID must be identical across all hops
  - `scope_reduction_valid()`: Scope can only shrink (global → regional → local)
  - `permission_bits_valid()`: Permission bits monotonic decreasing
- **Exit Condition**: Authority narrowing verified, monotonic narrowing guaranteed
- **Failure Behavior** (hard fail): Authority expansion detected → REJECTED, emit security alert
- **Next State**: PATH_SEALED

### 6. PATH_SEALED
- **Preconditions**: Authority validated, narrowing verified
- **Entry Action**:
  - Compute Merkle root over federation path:
    ```
    merkle_root = HASH(
      gateway_1 || gateway_2 || ... || gateway_n ||
      fee_accumulator || current_authority
    )
    ```
  - Write merkle_root to ledger (WAL entry)
  - Mark path as sealed (immutable for rest of execution)
- **Guard Functions**:
  - `path_not_empty()`: At least one gateway in path
  - `all_gateways_identified()`: All gateway identities resolved
  - `merkle_computation_deterministic()`: Identical inputs → identical root
- **Exit Condition**: Merkle root computed, written to WAL, path sealed
- **Failure Behavior** (hard fail): Merkle computation inconsistency → abort transaction
- **Next State**: FEE_COMPUTED

### 7. FEE_COMPUTED
- **Preconditions**: Path sealed, merkle root validated
- **Entry Action**:
  - Compute fee accumulation:
    ```
    fee_total = 
      fee_base +
      (hop_count * fee_per_hop) +
      (envelope_size * fee_per_byte)
    ```
  - Verify deterministic (same input → same fee)
  - Update ledger with fee_accumulated
  - Verify fee exceeds minimum and within max bounds
- **Guard Functions**:
  - `fee_computation_deterministic()`: Identical call → identical fee
  - `fee_exceeds_minimum()`: fee_total ≥ min_fee
  - `fee_within_maximum()`: fee_total ≤ max_fee
  - `fee_not_already_charged()`: Call not previously billed
- **Exit Condition**: Fee computed, deterministic, within bounds
- **Failure Behavior** (soft fail - TIMEOUT): If fee unreasonable, wait for operator confirmation (no automatic rejection)
- **Next State**: ROUTE_DECISION

### 8. ROUTE_DECISION
- **Preconditions**: Fee computed, path sealed, authority narrowed
- **Entry Action**:
  - Determine next hop:
    - If this gateway is final destination: set action = EXECUTE
    - Else: set action = FORWARD to next gateway in path
  - Verify next gateway accessible
  - Prepare forwarding parameters (wrapped envelope, fee state)
- **Guard Functions**:
  - `route_path_valid()`: Next gateway reachable (per policy + sealed-path proof, if used)
  - `destination_gateway_accessible()`: Can establish connection
  - `forward_authority_valid()`: Authority valid for next hop
- **Exit Condition**: Route decision deterministic, next hop identified
- **Failure Behavior** (soft fail - TIMEOUT): Gateway unreachable, retry with exponential backoff
- **Next State**: DELIVERING/FORWARDING

### 9. DELIVERING/FORWARDING
- **Preconditions**: Route decision made, all validations passed
- **Entry Action**:
  - If FORWARD:
    - Serialize envelope (same binary as received)
    - Wrap in MCP message
    - Send via MCP transport
    - Set timeout for ACK
  - If EXECUTE:
    - Execute call logic in this domain
    - Collect result/response
    - Mark as executed
- **Guard Functions**:
  - `envelope_not_modified()`: Serialized envelope identical to received
  - `mcp_transport_ready()`: Transport channel operational
  - `execution_permitted()`: Call allowed in this domain (authority permits)
  - `call_idempotent()`: Can safely retry if timeout
- **Exit Condition**: Call delivered (forwarded) or executed, result collected
- **Failure Behavior** (soft fail - TIMEOUT, NETWORK):
  - Network timeout: Retry up to 3 times
  - Delivery confirmed: Proceed to COMMITTED
  - Delivery failed after retries: Rollback (no ledger entry yet)
- **Next State**: COMMITTED (on success) or IDLE (on failure)

### 10. COMMITTED
- **Preconditions**: Call executed or forwarded successfully
- **Entry Action**:
  - Write final ledger entry:
    ```
    ledger_entry = {
      call_id, timestamp, state=COMMITTED,
      from_gateway, to_gateway, authority_after,
      fee_accumulated, merkle_root, execution_result
    }
    ```
  - Fsync ledger to persistent storage (WAL)
  - Update metrics
  - Emit success event
- **Guard Functions**:
  - `ledger_write_successful()`: Fsync completed without I/O errors
  - `metrics_updated()`: Call counters incremented
- **Exit Condition**: Ledger committed to disk, call lifecycle complete
- **Failure Behavior** (hard fail): If ledger write fails, panic (data integrity critical)
- **Next State**: IDLE (ready for next call)

---

## Guard Function Categories

### Replay Detection (RECEIVED state)
```
G: call_id_is_new()
   
Pseudocode:
  if (ledger.contains(call_id)):
    return REJECTED("replay detected")
  return APPROVED
```

Ledger query: O(1) hash lookup
Side-effect: None (query-only)

### Signature Validation (SIGNATURE_VERIFIED state)
```
G: signature_valid()

Pseudocode:
  public_key = resolve_source_id(signature.source_id)
  signature_payload = canonical_envelope_bytes   // see canonical envelope spec v1
  verified = crypto.verify(
    signature.sig_bytes, 
    signature_payload, 
    public_key
  )
  return verified ? APPROVED : REJECTED("invalid signature")
```

Deterministic: Same inputs → same result
Idempotent: Multiple calls safe, no state mutation

### Authority Narrowing (AUTHORITY_CHECKED state)
```
G: authority_narrowing_valid()

Pseudocode:
  current = parse_authority(envelope.authority)
  inherited = get_narrowed_authority_from_parent()
  
  if (current.source_id != inherited.source_id):
    return REJECTED("source_id mismatch")
  
  if NOT (current.scope ⊆ inherited.scope):
    return REJECTED("scope expansion detected")
  
  if (current.permissions > inherited.permissions):
    return REJECTED("permission expansion detected")
  
  return APPROVED
```

Scope ordering: global > regional > local > local_subdomain  
Monotonic: Scopes only decrease

### Merkle Sealing (PATH_SEALED state)
```
G: path_not_empty()

Pseudocode:
  gateways = resolve_next_hops_from_policy_and_proof(...)
  if (gateways.len() == 0):
    return REJECTED("empty path")
  
  merkle_root = compute_merkle(gateways, fee_accumulator)
  ledger.update(call_id, merkle_root)
  
  return APPROVED
```

Immutability: Path locked after Merkle computed
Determinism: Identical gateways → identical root

### Fee Determinism (FEE_COMPUTED state)
```
G: fee_computation_deterministic()

Pseudocode:
  fee = base_fee 
    + (hop_count * per_hop_fee)
    + (envelope.byte_length() * per_byte_fee)
  
  if (fee < MIN_FEE or fee > MAX_FEE):
    return SOFT_FAIL("fee out of bounds, awaiting operator confirmation")
  
  return APPROVED

Invariant:
  same_call_id + same_path + same_size => same_fee (always)
```

No conditional fees  
No dynamic adjustments  
No per-caller discount logic

---

## Crash Recovery

### Write-Ahead Log (WAL)

Each state transition writes **before** executing:

```
TRANSITION(RECEIVED → SIGNATURE_VERIFIED):
  WAL.append({
    call_id,
    state_from: RECEIVED,
    state_to: SIGNATURE_VERIFIED,
    guard_results: { sig_valid: true, ... },
    timestamp
  })
  execute_state_transition()

ON CRASH:
  on_startup() {
    ledger_entries = WAL.replay()
    for each entry in ledger_entries {
      call_id = entry.call_id
      state = entry.state_to
      
      # Restore call state without re-running guards
      # (guards already passed before write)
      RESTORE_CALL_STATE(call_id, state)
    }
  }
```

### Idempotency

All operations idempotent:

- **Signature verification**: Same signature → same result (no state mutation)
- **Authority check**: Same authority → same result (read-only)
- **Merkle root**: Same path → same root (deterministic hash)
- **Fee computation**: Same parameters → same fee (pure function)

Re-executing after crash produces identical results.

---

## Error Handling Summary

### Hard Failures (State Rejected, No Ledger Side-Effect)
- Replay detected
- Invalid signature
- RC-T immutability violated
- Authority expansion detected
- Merkle computation inconsistency

**Action**: Emit REJECTED event, log security alert, drop call

### Soft Failures (Timeout, Network, Configurable)
- Gateway unreachable (TIMEOUT)
- Network error during DELIVERING (TIMEOUT)
- Fee out of bounds (awaits confirmation)

**Action**: Retry with exponential backoff, emit status event, allow operator override

### Data Integrity Failures (Panic)
- Ledger write failed (COMMITTED state)
- Cryptographic library panic

**Action**: Panic (data consistency non-negotiable)

---

## Concurrency & Ledger Serialization

### Per-Call-ID Serialization

```
[Call-1]  [Call-2]  [Call-3]  [Call-1]  [Call-2]
  ↓         ↓         ↓         ↓         ↓
[Queue-1][Queue-2][Queue-3][Queue-1][Queue-2]
  │         │         │         │         │
  └─────────┴─────────┴─────────┴─────────┘
         Single-threaded dispatcher
         (multiple pools for different call_ids)
```

- Multiple calls execute concurrently
- Same `call_id` always serialized
- No cross-call race conditions
- Ledger transactions all-or-nothing per call

---

## Testing Strategy

### Unit Tests (Per Guard Function)

```rust
#[test]
fn test_authority_narrowing_valid() {
  let current = Authority { source: 1, scope: Regional };
  let inherited = Authority { source: 1, scope: Global };
  assert!(authority_narrowing_valid(&current, &inherited));
}

#[test]
fn test_authority_expansion_rejected() {
  let current = Authority { source: 1, scope: Global };
  let inherited = Authority { source: 1, scope: Regional };
  assert!(!authority_narrowing_valid(&current, &inherited));
}
```

### Integration Tests (State Machine)

```rust
#[test]
fn test_state_machine_happy_path() {
  let mut sm = RacStateMachine::new();
  
  sm.transition_to(RECEIVED, &envelope);
  assert_eq!(sm.state(), RECEIVED);
  
  sm.transition_to(SIGNATURE_VERIFIED);
  assert_eq!(sm.state(), SIGNATURE_VERIFIED);
  
  // ... continue through COMMITTED
}

#[test]
fn test_replay_detection() {
  let mut sm1 = RacStateMachine::new();
  sm1.transition_to(RECEIVED, &envelope); // First call
  
  let mut sm2 = RacStateMachine::new();
  let result = sm2.transition_to(RECEIVED, &envelope); // Same call_id
  
  assert_eq!(result, Err("replay detected"));
}
```

### Crash Recovery Tests

```rust
#[test]
fn test_wal_recovery() {
  let mut sm = RacStateMachine::new();
  sm.transition_to(RECEIVED, &envelope);
  sm.transition_to(SIGNATURE_VERIFIED);
  
  // Simulate crash
  drop(sm);
  
  // Recover from WAL
  let recovered_sm = RacStateMachine::recover_from_wal();
  assert_eq!(recovered_sm.state(), SIGNATURE_VERIFIED);
  assert_eq!(recovered_sm.call_id(), envelope.call_id());
}
```

---

## Performance Characteristics

| Operation | Time | Space | Notes |
|-----------|------|-------|-------|
| Signature Verify | ~5ms | O(1) | Crypto library dependent |
| Authority Check | ~1ms | O(1) | Set comparison bitwise |
| Merkle Root | ~2ms | O(n) | Linear in path length |
| Fee Computation | <1ms | O(1) | Arithmetic only |
| Ledger Write (WAL) | ~10ms | O(1) | Fsync to disk, amortized |
| Per-State Transition | ~20ms | O(1) | Sum of above |

---

## Version History

- **v1.0** (Era 5): Initial production specification
  - 10-state machine
  - Zero-trust validation
  - Crash-recovery safe
  - Deterministic routing & fees

---

## References

- [RAC System Architecture](architecture.md)
- [RAC-over-MCP Adapter Design](adapter-design.md)
- [Core Types & Interfaces](types-interfaces.md)
