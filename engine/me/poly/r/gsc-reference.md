# POLY LEDGER — Quick Reference

| Component | File | Role |
|-----------|------|------|
| GlobalState | state/state_model.rs | Canonical state + merkle root |
| StateDelta | state/state_delta.rs | Per-execution changes |
| Snapshot | state/snapshot.rs | Rollback checkpoint |
| FebA | evidence/feba.rs | Final Evidence Bundle |
| Proposer | consensus/proposer.rs | State root proposal |
| Validator | consensus/validator.rs | Verify proposal |
| Quorum | consensus/quorum.rs | ASC-weighted vote (67% threshold) |
| Block | ledger/block.rs | Poly block (immutable) |
| PolyLedger | ledger/commit.rs | Append-only chain |
| anchor() | ledger/anchor.rs | O-zone immutability |
| GscEngine | (orchestrator) | Ties all together |

## NKC: GSC-001..008

## Pipeline: execution -> delta -> FebA -> consensus -> block -> anchor -> sync

## Guarantees: deterministic + consistent + auditable + rollback + economic finality