# Remote Actor Call

## Intent
RAC is the invocation pattern that carries actor intent into remote or mediated execution.

## Core Definition
- EN: RAC means Remote Actor Call or Remote Actor Command, depending on whether emphasis is invocation or control.
- VI-85: RAC la co che goi lenh actor tu xa, co the nhan manh vao call hoac command tuy ngu canh.

## Runtime Role
- Entry path from actor intent to kernel event.
- Carries target RFN or execution envelope.
- Can transport UFP/UIP payloads with authority metadata.

## Sequence Position
Actor -> RAC -> KernelEvent -> Gate -> Execution -> Commit -> Response

## Governance Meaning
RAC never bypasses authority. It is transport and invocation, not final permission.
