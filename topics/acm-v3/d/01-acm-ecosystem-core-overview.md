# ACM Ecosystem v3 — Core Overview (Draft)

Source: `T:/docs/infra/ACM ecosystem kiến trúc cốt lõi và NKC hạt nhân hiến định.html`

## Scope
- ACM runtime as authority enforcement core.
- NKC 1.5.0 phase alignment (A–E) and hook routing.
- Deterministic execution constraints.

## Core Principles
- Deterministic execution only (no AI autonomy, no randomness).
- Authority flows must pass NKC phase gates.
- Evidence emission ties to late-phase (E) settlement.

## Interfaces
- Hook registry (expanded to 32 hook points) used for pre/post execution policy.
- Authority scope matrix (vertical: Authority/Domain/Local; horizontal: Private/Community).

## ACME Implication
- ACME issues consensus decisions, not execution.
- ACME outputs must be traceable and compatible with ACM hook gating.
