# RAC Core Infrastructure — Module Map (Implementation Target)

This file defines a suggested module map for `ha:/e/{rr,hace}/infra/core/rac/*` implementations.

## Proposed module tree

```text
infra/core/rac/
├── id/
│   ├── call_id.*               # deterministic call_id derivation
│   └── correlation_id.*        # trace correlator (non-idempotency key)
├── envelope/
│   ├── v1_encode.*             # canonical byte-level encoder
│   ├── v1_decode.*             # strict decoder (no permissive parsing)
│   └── signing_region.*        # exact signature coverage helpers
├── crypto/
│   ├── signer.*                # sign canonical bytes
│   └── verifier.*              # verify signatures
├── federation/
│   ├── merkle.*                # root computation
│   ├── proof.*                 # inclusion proof types
│   └── verify.*                # proof verification
├── fee/
│   ├── model.*                 # fee computation (integers only)
│   └── validate.*              # fee verification contract
├── ledger/
│   ├── outbound.*              # outbound idempotency
│   ├── inbound.*               # inbound replay protection
│   └── wal.*                   # write-ahead log hooks
├── errors/
│   └── taxonomy.*              # stable error codes
└── vectors/
    ├── layout.md               # test vector layout
    └── fixtures/*              # hex/bin fixtures
```

## Separation of concerns

- Transport bindings live in `ha:/e/*/infra/io/rac/*` (MCP/HTTP/etc).
- Macro orchestration lives in `ha:/e/*/me/race/*` (DSL/workflows).

