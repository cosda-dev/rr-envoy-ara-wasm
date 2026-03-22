# RAC (Remote Actor Call) Knowledge Base

## Overview

RAC is a **deterministic, authority-aware IO protocol** for remote actor calls across surfaces/domains. This knowledge base documents RAC canon, reference specs, and implementation notes.

Canonical AIL sources (authoritative):
- `k/topics/rac/c/rac-core-architecture.ail`
- `k/topics/rac/c/rac-glossary.ail`
- `k/topics/rac/c/comet-architecture-canon.ail`
- `k/topics/rac/r/canonical-envelope-spec.ail`
- `k/topics/rac/r/boundary-invariants-reference.ail`

## Core Concepts

### What is RAC?

Remote Actor Call (RAC) is:
- **Zero-trust**: Every call validated independently across federations
- **Deterministic**: Replay-safe, fee-deterministic, route-deterministic  
- **Federated**: Supports multi-hop authority narrowing across domains
- **Opaque**: Call envelope sealed after initial validation, preventing tampering

### Key Characteristics

- **Signature-based Authority**: Canonical envelope signature verifies call integrity
- **Authority Narrowing**: Each hop can only narrow (not expand) authority
- **Merkle-sealed Paths**: Routes cryptographically sealed before dispatch
- **Fee Determinism**: Fee accumulation deterministic across all hops
- **Rejection Safety**: Failed validations have no ledger side-effects

## Documentation Structure

### k/topics/rac/
- `README.md` - This file
- `c/` - Canon (sealed AIL)
- `r/` - Reference (stable AIL)
- `d/` - Draft (working AIL)
- `x/` - Extension (partner/vendor AIL)
- `architecture.md` - RAC system architecture and patterns
- `state-machine.md` - Gateway state machine specification v1.0
- `adapter-design.md` - RAC-over-MCP adapter architecture
- `types-interfaces.md` - Core types and trait definitions

### k/engine/infra/io/rac/
- Rust implementation skeletons
- Transport layer integrations
- Protocol bindings

## Quick Reference

### State Machine (10 States)
1. **IDLE** - Awaiting call receipt
2. **RECEIVED** - Call envelope received
3. **SIGNATURE_VERIFIED** - Envelope signature validated
4. **RC_T_VALIDATED** - RC-T / transport-profile immutability checked
5. **AUTHORITY_CHECKED** - Authority narrowing verified
6. **PATH_SEALED** - Merkle sealing completed
7. **FEE_COMPUTED** - Fee accumulation finalized
8. **ROUTE_DECISION** - Routing decision made
9. **DELIVERING/FORWARDING** - Call in transit
10. **COMMITTED** - Call ledger recorded

### Guard Functions
Each state transition has guards that enforce:
- Replay detection
- Signature validation  
- RC-T immutability (locked after first validation)
- Authority progression (monotonic narrowing only)
- Merkle integrity
- Deterministic fee computation

## Key Files

- [Architecture Overview](architecture.md)
- [State Machine Specification v1.0](state-machine.md)
- [RAC-over-MCP Adapter Design](adapter-design.md)
- [Core Types & Interfaces](types-interfaces.md)

---

Generated from ChatGPT conversations: RAC-ARA action Adapter Analysis, RAC-over-MCP Adapter Analysis, RACE MCP Adapter
