# Hace Local

## Intent
Hace Local is the edge runtime and assembly environment where actors, APE engines, and local artifacts execute with controlled ownership and sync upward into Helio and Comet.

## Core Definition
- EN: Hace Local is the local-first runtime controller for build, orchestration, and sealed execution.
- VI: Hace Local la runtime controller local-first cho build, orchestration, va sealed execution.

## FES Structure
`<engine>/{ core/*, mod/*, x/{plg-, wid-, pkg-, hok-, adt-}/*, orch.rs, orch.oce, hace.sio, manifest.ail }`

## Governance Boundaries
- `core/*`: Royal/Hace-controlled base.
- `mod/*`: certified extension layer.
- `x/*`: assembled vendor or AIA implementations, no authority creation.
- `orch.rs` and `orch.oce`: orchestration logic and sealed orchestration contract.
- `hace.sio`: sealed platform request and assembly descriptor.

## Engine Rules
- IPO: input, process/pass, output.
- PEG: port, execute, gate.
- O-A-E: ownership, actor, execute.
- ARA: Actor Right Action grounded in memory-safe Rust ownership and real-world legal alignment.
