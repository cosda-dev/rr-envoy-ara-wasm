# RAC Core Infrastructure — Roadmap (Implementation)

Target implementations:
- `engine/rr/infra/core/rac/`
- `engine/hace/infra/core/rac/`

## Phase 1 — Contracts & Types
- Define stable types: `CallId`, `CorrelationId`, `Hash32`, `Sig64`
- Define error taxonomy (codes + mapping)

## Phase 2 — Canonical Envelope v1
- Implement strict encoder/decoder (manual byte layout)
- Implement signing-region helpers
- Add golden vectors for encode/decode

## Phase 3 — Crypto
- Implement deterministic signing + verification (Ed25519 or approved)
- Add vectors for signatures (when deterministic key material provided)

## Phase 4 — Federation Merkle
- Implement root computation + inclusion proof verify
- Add vectors for merkle roots/proofs

## Phase 5 — Deterministic Fee Core
- Implement integer fee model (minor units + bps)
- Add vectors for fee computation + verification

## Phase 6 — Ledger/WAL Contracts
- Implement interface layer + reference in-memory adapter
- Add crash-safety integration notes for RACE and gateways

## Phase 7 — Integration
- RACE macro engine consumes core primitives
- RAC I/O layer transports canonical bytes unchanged

