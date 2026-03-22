# RAC (Remote Actor Call) - Complete Documentation Index

**Version**: 1.0 (Era 5)  
**Status**: Production-Ready Specification  
**Last Updated**: Era 5

---

## Quick Navigation

### For Architects & Designers
1. [RAC System Architecture](architecture.md) - System design + federation model
2. [State Machine Specification v1.0](state-machine.md) - Full 10-state FSM with guards
3. [Core Types & Interfaces](types-interfaces.md) - Trait definitions + examples
4. `k/topics/rac/c/comet-architecture-canon.ail` - COMET (RAC/RAB/RAM/RAX) as Actor Internet Layer

### For Implementers
1. [Implementation Roadmap](../../engine/infra/io/rac/ROADMAP.md) - 9-phase development plan
2. [Module Overview](../../engine/infra/io/rac/MODULES.md) - Rust module structure + integration points
3. [RAC-over-MCP Adapter Design](adapter-design.md) - Serialization + transport

### For Operators & Integrators
1. [Quick Reference](#quick-reference) - Below
2. [Architecture Overview](architecture.md#system-overview) - Component interactions
3. [Performance Characteristics](#performance-characteristics) - Benchmarks + targets

---

## Documentation Tree

```
k/topics/rac/
├── README.md                    ← START HERE (overview + navigation)
├── architecture.md              ← System design, federation, security model
├── state-machine.md             ← 10-state FSM, guards, error handling
├── adapter-design.md            ← Rust adapter (base64, MCP transport)
└── types-interfaces.md          ← Core traits, examples, actor system

k/engine/infra/io/rac/
├── README.md                    ← Project setup + overview
├── Cargo.toml                   ← Rust package configuration
├── lib.rs                        ← Library structure
├── MODULES.md                   ← Detailed module guide
├── ROADMAP.md                   ← 9-phase implementation plan
└── (implementation files - WIP)
    ├── transport/
    ├── serialization/
    ├── gateway/
    └── adapter/
```

---

## Quick Reference

### What is RAC?

**Remote Actor Call** - deterministic, authority-aware IO protocol for remote actor calls across surfaces/domains.

**Key Characteristics**:
- ✓ Zero-trust validation (every call independently verified)
- ✓ Deterministic routing (no dynamic re-routing)
- ✓ Authority narrowing (monotonic only, never expanding)
- ✓ Crash-recoverable (Write-Ahead Log)
- ✓ Replay-safe (deterministic `call_id` + ledger)
- ✓ Fee-deterministic (no conditional charges)

### Core Components

| Component | Purpose | Location |
|-----------|---------|----------|
| **RAC Server** | Initiates calls, creates envelope | Actor domain |
| **RAC Gateway** | Validates & executes/forwards | Each domain |
| **RAC-over-MCP Adapter** | Serializes/deserializes envelopes | Transport bridge |
| **MCP Channel** | Carrier-only transport | Network |
| **Ledger** | Replay detection + call recording | Gateway storage |

### State Machine (10 States)

```
IDLE → RECEIVED → SIGNATURE_VERIFIED → RC_T_VALIDATED → 
AUTHORITY_CHECKED → PATH_SEALED → FEE_COMPUTED → ROUTE_DECISION → 
DELIVERING → COMMITTED
```

**Key Guards**:
- **Replay**: Call ID not in ledger
- **Signature**: Envelope signature cryptographically valid  
- **Authority**: Scope reduction (narrowing only)
- **Path**: Merkle root sealing
- **Fee**: Deterministic computation

### Authority Model

```
Scope Ordering: Global > Regional > Local > LocalSubdomain
                  3          2          1           0

Narrowing Rule: next_scope ≤ prev_scope (monotonic decreasing)

Example:
  Domain A: authority = [Global, permissions=0xFF]
    ↓ Gateway validates, narrows scope
  Domain B: authority = [Regional, permissions=0x0F]
    ↓ Gateway validates, narrows scope
  Domain C: authority = [Local, permissions=0x07]
```

### Call Flow (2-Hop Example)

```
Actor1 (Domain A)
  │ new canonical RAC envelope:
  │   - call_id: 16 bytes (deterministic)
  │   - correlation_id: 16 bytes (trace)
  │   - profile_hash: RC-T hash (transport profile)
  │   - federation_merkle: commitment (if federation)
  │   - signature: over canonical bytes
  │
  ↓
[RAC Gateway A]
  │ validates: signature ✓, authority ✓, federation commitment ✓, fee ✓
  │ narrows authority: [Global] → [Regional]
  │ decision: NOT final destination
  │ action: forward to next hop (per policy/path proof)
  │
  ↓ (via RAC-over-MCP Adapter & MCP Channel)
  │ - serialize envelope to base64
  │ - wrap in MCP message (opaque to MCP layer)
  │ - transport sends
  │
  ↓
[RAC Gateway B]
  │ receives deserialized envelope
  │ validates: signature ✓, authority ✓, federation commitment ✓
  │ narrows authority: [Regional] → [Local]
  │ decision: final destination ✓
  │ action: execute call
  │ executes: Actor2.execute(envelope) → result
  │ records: ledger.record_call(call_id)
  │
  ↓
Result → Actor1
```

---

## Performance Characteristics

### Per-Component Latency

| Component | Operation | Target | Status |
|-----------|-----------|--------|--------|
| **Signature** | RC-T verification | < 10ms | Design |
| **Authority** | Narrowing check | < 1ms | Design |
| **Merkle** | Root computation | < 2ms | Design |
| **Fee** | Deterministic calc | < 1ms | Design |
| **Ledger** | Record write | < 10ms | Design |
| **Serialization** | Envelope round-trip | < 200µs | Design |
| **Transport** | Send (with ACK) | ~50ms | Network-dependent |
| **Full FSM** | All 10 states | < 100ms | Design |

### Throughput

- **Single Gateway**: > 1,000 calls/sec (concurrent)
- **Simple Serialization**: > 5,000 envelopes/sec

### Storage

- **Ledger Entry**: ~200 bytes (call_id + metadata)
- **Call ID**: UUID (16 bytes)
- **Envelope**: Typically 500-5,000 bytes

---

## Integration Checklist

### For Teams Adopting RAC

- [ ] Read [Architecture Overview](architecture.md)
- [ ] Understand [State Machine](state-machine.md) (bookmark and read thoroughly)
- [ ] Review [Core Types](types-interfaces.md) for your domain's actors
- [ ] Implement RacActor trait for your actors
- [ ] Deploy RacGateway instance for your domain
- [ ] Set up ledger (in-memory or persistent)
- [ ] Configure MCP transport to peer gateways
- [ ] Run integration tests
- [ ] Load test with realistic call volumes
- [ ] Deploy to production (canary → full rollout)

### For Infrastructure Teams

- [ ] Provision gateway instances per domain
- [ ] Set up persistent ledger storage (or use in-memory for testing)
- [ ] Configure gateway discovery service
- [ ] Set up monitoring/logging
- [ ] Plan crash recovery procedures
- [ ] Establish SLA targets (latency, availability)

### For Security Teams

- [ ] Review [State Machine Specification](state-machine.md) - "Security Model" section
- [ ] Verify authority narrowing implementation
- [ ] Audit envelope signature generation (covers canonical bytes, incl. `profile_hash`)
- [ ] Test replay detection
- [ ] Verify no authority expansion possible
- [ ] Check Merkle sealing prevents path tampering
- [ ] Review cryptographic library selection

---

## Key Design Decisions

### 1. Zero-Trust Per-Gateway
Each gateway independently validates every call. No trust transitivity across hops.

**Rationale**: Prevents compromise in one domain from affecting others.

### 2. Opaque Envelope Transport
MCP channel cannot inspect RAC payload. 100% carrier-only semantics.

**Rationale**: Clean layering, prevents unintended coupling, allows MCP evolution independently.

### 3. Authority Monotonic Narrowing Only
Once delegated, authority can only narrow at subsequent gateways.

**Rationale**: Prevents privilege escalation attacks, makes authorization analyzable.

### 4. Deterministic Routing & Fees
All routing decisions and fee calculations deterministic (given same input → same output).

**Rationale**: Prevents speculative execution bugs, makes behavior reproducible, enables auditing.

### 5. Call-ID Based Replay Detection
Ledger prevents same call_id twice (simple, effective).

**Rationale**: Works across all domains, survives crashes (persistent ledger), O(1) lookup.

### 6. Write-Ahead Log for Crash Recovery
All state transitions logged before execution.

**Rationale**: Idempotent recovery, no ledger inconsistency, minimal performance cost.

---

## FAQ

### Q: Can authority be delegated to a broader scope?
**A**: No. Authority can only narrow (become more restricted) at each hop. Attempts to expand authority are rejected with `AuthorityExpansion` error.

### Q: What happens if a gateway crashes mid-call?
**A**: Write-Ahead Log ensures consistency. On restart, replay WAL entries to restore state. Incomplete calls not committed to ledger.

### Q: How does replay detection work?
**A**: Each call has unique `call_id` (UUID). Gateway checks ledger on RECEIVED state. If call_id exists, rejected immediately (hard fail, no side-effects).

### Q: Can MCP layer inspect RAC content?
**A**: No. RAC envelope is opaque (base64-encoded blob) to MCP. MCP cannot read call_id, authority, etc. Only RAC Gateway reads content.

### Q: What if network drops during call forwarding?
**A**: Soft fail (TIMEOUT). Adapter retries with exponential backoff (3 attempts). If all fail, call not recorded in ledger. Sender can retry entire call.

### Q: Is fee computation configurable per-call?
**A**: No. Fee is deterministic function: `fee = base_fee + (hops * hop_fee) + (size * byte_fee)`. All parameters fixed per gateway. No conditional logic.

### Q: How many hops can a call traverse?
**A**: Theoretically unlimited. Practically limited by:
- Call TTL (prevents infinite loops)
- Merkle root computation (linear in hop count)
- Performance requirements

Recommended: ≤ 10 hops. Test performance for your domain.

### Q: What's the difference between RAC-ARA and RAC-over-MCP?
**A**: 
- **RAC-ARA**: Remote Actor Call over Action Runtime (internal)
- **RAC-over-MCP**: RAC over Model Context Protocol (external federation)

Both use same state machine and validation logic.

---

## Common Patterns

### Pattern 1: Simple Local Execution
Actor calls locally (no federation):
```
Actor → Gateway (local) → execute → result
```

### Pattern 2: Forward to Peer Gateway
Actor calls across domain boundary:
```
Actor → Gateway-A → (MCP adapter) → Gateway-B → execute → result
```

### Pattern 3: Multi-Domain Federation Chain
Complex orchestration across 3+ domains:
```
Actor → GW-A → GW-B → GW-C → execute → (no results back, fire-and-forget)
```

### Pattern 4: Conditional Routing
Gateway decides where to route based on authority:
```
Actor → Gateway → [if scope==Global: → GW-B] 
                  [if scope==Regional: → GW-C]
                  [if scope==Local: execute locally]
```

---

## Troubleshooting

### Issue: "Replay detected" error
**Cause**: Same call_id sent twice  
**Solution**: Ensure NEW call_id each time. Check UU ID generation.

### Issue: "Authority expansion detected" error
**Cause**: Call tries to expand authority at a gateway  
**Solution**: Check your authority narrowing logic. Verify scopes decrease monotonically.

### Issue: "Invalid signature" error
**Cause**: Envelope signature doesn't match canonical bytes  
**Solution**: Verify signature is computed over ENTIRE envelope (including call_id, params, authority, route). Check key management.

### Issue: Gateway timeout
**Cause**: Next gateway unreachable or slow  
**Solution**: Check network connectivity to peer. Review gateway logs. Increase timeout threshold (if acceptable for use case).

### Issue: Ledger inconsistency
**Cause**: Ledger corrupted or  partially written**Solution**: Could happen. Use persistent ledger (not in-memory). Run recovery from WAL. Contact infrastructure team.

---

## Further Reading

1. **For Cryptography**: Review envelope signature scheme (see state-machine.md)
2. **For Networking**: Review MCP specification (external link)
3. **For Performance**: Review benchmarks (`k/engine/infra/io/rac/ROADMAP.md` Phase 9)
4. **For Security**: Review authority model (architecture.md) + state machine (state-machine.md)

---

## Version & Changelog

### v1.0 (Era 5)
- [x] Core 10-state gateway FSM
- [x] Authority narrowing validation
- [x] Replay detection
- [x] Fee determinism
- [x] Merkle sealing
- [x] Crash recovery (WAL)
- [x] RAC-over-MCP adapter design
- [x] Rust implementation skeleton
- [x] Complete documentation

### v1.1 (Era 6 - Planned)
- [ ] HTTP transport option (in addition to MCP)
- [ ] Per-call accounting/billing
- [ ] Advanced tracing/telemetry
- [ ] Distributed ledger option (Merkle tree proof verification)

---

## Support & Contact

- **Architecture Questions**: See [architecture.md](architecture.md)
- **Implementation Help**: See [ROADMAP.md](../../engine/infra/io/rac/ROADMAP.md)
- **State Machine Details**: See [state-machine.md](state-machine.md)
- **Type Definitions**: See [types-interfaces.md](types-interfaces.md)

---

## License

All RAC documentation and specifications Copyright © 2024 HACE Studio.

---

**Index Generated**: Era 5  
**Next Review**: Era 6 Planning Cycle
