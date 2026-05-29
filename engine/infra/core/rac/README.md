# RAC Core Infrastructure (Engine Core)

**Status**: Knowledge artifacts (spec + contracts)  
**Location**: `ha:/k/engine/infra/core/rac/`  
**Build Targets (implementation)**:
- `ha:/e/rr/infra/core/rac/` → `engine/rr/infra/core/rac/`
- `ha:/e/hace/infra/core/rac/` → `engine/hace/infra/core/rac/`

This subtree defines the **DNA/Core primitives** used by **RACE (RAC Macro Engine)** to implement COMET/RAC protocol logic.

## Scope

`infra/core/rac` focuses on:
- canonical envelope primitives (encode/decode core, signature coverage)
- deterministic identifiers (`call_id`, `correlation_id`)
- cryptography boundaries (sign/verify)
- federation commitment (Merkle root + proof types)
- deterministic fee model (integers only in fee-critical paths)
- ledger/WAL interfaces (idempotency + crash recovery hooks)
- error taxonomy (stable error codes)
- test vector layout (multi-runtime byte-identical verification)

## Non-goals

- transport/carrier bindings (belongs to `ha:/k/engine/infra/io/rac/`)
- macro orchestration DSL (belongs to `ha:/k/engine/me/race/`)
- kernel scheduling/execution (belongs to Kernel/RR)

## Canonical references

- COMET (Actor Internet Layer): `k/topics/rac/c/comet-architecture-canon.ail`
- RAC envelope spec v1: `k/topics/rac/r/canonical-envelope-spec.ail`
- Boundary invariants: `k/topics/rac/r/boundary-invariants-reference.ail`
- RACE engine: `k/engine/me/race/README.md`

## Knowledge structure

- `c/` canon (sealed)
- `r/` reference contracts
- `d/` draft notes
- `x/` extensions (vectors/layout helpers)
