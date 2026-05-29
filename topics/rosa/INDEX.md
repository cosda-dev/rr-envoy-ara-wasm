# ROSA Topic Index

## File Organization

```
rosa/
  meta.ail                            ← Topic metadata
  
  c/ (Canonical/Core)
    csa-rosa-core.ail                 ← Core concepts, 10-layer architecture
    csa-authority-system.ail          ← ACE/HKCS/ARM components
  
  d/ (Data/Documentation)
    csa-datatypes.ail                 ← All data structures, types
    csa-evidence-bundle.ail           ← EvidenceBundle, causality proof
  
  x/ (Execution)
    csa-executor-design.ail           ← Reality Reactor phases (REH/RAD/RSC/RMB/RHB)
    csa-strategy-selection.ail        ← RSM (Royal Strategy Manager)
  
  r/ (Rules/Rights)
    csa-authority-rules.ail           ← Right matrix, governance rules, ARM logic
  
  a/ (Actors/APE)
    csa-actor-model.ail               ← Actor types (AH/AG/AT), APE pattern
  
  g/ (Governance)
    csa-governance-decision.ail       ← ACM/RCM/BCA, Poly Ledger
```

## Document Map

| File | Purpose | Audience |
|------|---------|----------|
| **csa-rosa-core.ail** | Foundation, 10 layers, 3 principles | Architects, Engineers |
| **csa-authority-system.ail** | ACE/HKCS/ARM verification flow | Authorization engineers |
| **csa-datatypes.ail** | Rust-like type definitions | Implementation teams |
| **csa-evidence-bundle.ail** | Audit trail, immutability | Auditors, Governance |
| **csa-executor-design.ail** | Reactor phases, determinism | Execution layer implementers |
| **csa-strategy-selection.ail** | Cost model, resource allocation | Platform operators |
| **csa-authority-rules.ail** | Right matrix, enforcement | Policy engineers |
| **csa-actor-model.ail** | AH/AG/AT types, APE pattern | System integrators |
| **csa-governance-decision.ail** | ACM/RCM/BCA, Poly Ledger | Governance teams |

## Reading Path

**For Quick Understanding:**
1. Start: `csa-rosa-core.ail` (sections 1-3)
2. Key: `csa-authority-system.ail` (overview)
3. Practice: Examples in each zone

**For Deep Implementation:**
1. Core: `csa-rosa-core.ail` (complete)
2. Data: `csa-datatypes.ail` (all types)
3. Execute: `csa-executor-design.ail` (reactor details)
4. Authority: `csa-authority-system.ail` + `csa-authority-rules.ail`
5. Governance: `csa-governance-decision.ail` (full process)

**For Governance & Audit:**
1. Policy: `csa-governance-decision.ail`
2. Evidence: `csa-evidence-bundle.ail`
3. Rules: `csa-authority-rules.ail`
4. Audit trail: Poly Ledger records

## Key Concepts

### Constitutional Execution
- Authority precedes execution (principle 1)
- Embedded governance (not bolted on)
- Civilization-grade infrastructure

### Technology
- **Reality Reactor**: Isolated mutation engine
- **Evidence Bundle**: Immutable audit trace
- **Poly Ledger**: Append-only replicated storage
- **AAGA Gate**: Authority verification

### Governance
- **ACM**: Consensus model (66% threshold)
- **RCM**: Rule contracts
- **BCA**: Causality attestation
- **Right Matrix**: Flexible permission model

## Cross-Topic References

- [RAC Protocol](../rac/) — Constitutional protocol for actor communication
- [Rada Architecture](../rada/) — Routing & relay infrastructure
- [Hyda Storage](../hyda/) — Memory & state management
- [Reda Interaction](../reda/) — Actor interface design
- [Hasi Infrastructure](../hasi/) — System infrastructure

## Changelog

| Date | Change | Author |
|------|--------|--------|
| 2026-03-16 | Initial CSA knowledge base creation | CSA |

---

**Last Updated**: 2026-03-16  
**Status**: Active Knowledge Base  
**Authority**: CSA (Chief System Architect)
