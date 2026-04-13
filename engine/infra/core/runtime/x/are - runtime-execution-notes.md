# Runtime Execution Notes

## Draft Intent
This draft consolidates additional execution knowledge inferred from the scanned Royda and ARE sources.

## Extracted Runtime Signals
- Mother engines define namespace ceilings and seal boundaries.
- RFN is the direct executable leaf.
- RAC is the actor-to-kernel invocation lane.
- Function teleport requires authority validation, capability compatibility, and ownership continuity.
- FAP and RRP form dual addressing: logical and physical.
- FEH enables replay, drift detection, and runtime traceability.

## Important Adjacent Terms
- DIM snapshot: context capture for replay and coordination.
- KernelEvent: normalized event form after RAC entry.
- Gate layers: authority and governance checks before execution.
- Poly write / commit: persistent write-back after execution.

## Draft Runtime Formula
`execute = gate(bind(route(actor_intent, FAP/RFN, particle_bundle))) -> output -> FEH -> materialize(RRP)`
