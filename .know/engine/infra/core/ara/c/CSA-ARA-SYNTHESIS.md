# CSA ARA Knowledge Synthesis - Authority Right Action

```yaml
header:
  id: AIL://hace.engine.infra.core.ara-synthesis.v1
  intent: KNOWLEDGE_SYNTHESIS
  status: CANONICAL
  locale: vi-85
  version: "1.0.0"
  date: 2026-03-08
  synthesizer: CSA (Chief System Architect)
  
  sources:
    primary:
      - T:/hace/.know/infra/core/ara/c/00-overview.ail
      - T:/hace/.know/infra/core/ara/c/01-algebra-model.ail
      - T:/hace/.know/infra/core/ara/c/02-ara32-spec.ail
      - T:/hace/.know/infra/core/ara/c/03-ara64-spec.ail
      - T:/hace/.know/infra/core/ara/c/04-rac-raic-integration.ail
      - T:/hace/.know/infra/core/ara/c/05-nkc-acm-alignment.ail
      - T:/hace/.know/infra/core/ara/c/99-canon-declaration.ail
    
    additional:
      - T:/hace/.know/infra/core/ara/c/* (14+ canonical specs)
      - T:/hace/.know/infra/core/ara/x/csa/* (11+ CSA insights)
      - T:/hace/.know/infra/core/ara/e/* (5+ ARME specs)
```

## 🎯 Executive Summary (Vi)

**ARA (Authority Right Action)** là hệ thống quản lý thẩm quyền (authority model) nền tảng của Alliance, thay thế RBAC bằng một **đại số xác định** (deterministic algebra) dựa trên **bitmask lattice**.

### Core Innovation

> **"Authority is a point in a bounded lattice, not a member of a role set"**
> 
> **"Quyền hạn là một điểm trong lattice bị chặn, không phải thành viên của tập vai trò"**

ARA giải quyết 4 vấn đề cốt lõi của RBAC:
1. ✅ **Role Explosion** → Algebraic reduction
2. ✅ **No Structural Awareness** → Multi-dimensional encoding
3. ✅ **No Deterministic Partial Order** → Lattice structure
4. ✅ **Transport Leakage** → Transport-independent tokens

---

## 📊 ARA Architecture Overview

```yaml
ara_system:
  versions:
    ara32: Legacy single-domain (32-bit)
    ara64: Multi-domain canonical (64-bit)
    
  evaluation:
    method: Bitwise AND comparison
    complexity: O(1)
    deterministic: true
    transport_independent: true
    
  formal_model:
    structure: Distributive bounded lattice
    ordering: Partial order (⊑)
    join: Bitwise OR (∨)
    meet: Bitwise AND (∧)
    bottom: 0x0000_0000_0000_0000
    top: CRD-issued maximum
```

---

## 🏗️ Part 1: ARA-64 Canonical Specification

### 1.1 Bitmask Layout

```
bit 63                                                      bit 0
┌─────────────────┬────────────────────────────────┬────────────────┐
│  DOMAIN (16)    │        ACTION (32)              │  CONTROL (16)  │
│  bits 63–48     │        bits 47–16               │  bits 15–0     │
└─────────────────┴────────────────────────────────┴────────────────┘
```

**Representation**: Big-endian, unsigned 64-bit integer

```yaml
ara64_structure:
  total_bits: 64
  endianness: big-endian
  
  field_breakdown:
    domain:
      position: bits 63-48
      width: 16 bits
      type: Bitset (Mother Engine domains)
      
    action:
      position: bits 47-16
      width: 32 bits
      type: Bitset (capability classes)
      
    control:
      position: bits 15-0
      width: 16 bits
      type: Bitset (execution constraints)
```

### 1.2 DOMAIN Field (16 Mother Engines)

```yaml
domain_mapping:
  D0_0x0001:  {codename: as,  engine: "Sovereign Gate"}
  D1_0x0002:  {codename: i,   engine: "Identity"}
  D2_0x0004:  {codename: a,   engine: "Auth"}
  D3_0x0008:  {codename: e,   engine: "Economy"}
  D4_0x0010:  {codename: k,   engine: "Kernel"}
  D5_0x0020:  {codename: rc,  engine: "Constitution"}
  D6_0x0040:  {codename: c,   engine: "Connectivity"}
  D7_0x0080:  {codename: b,   engine: "Bridge"}
  D8_0x0100:  {codename: u,   engine: "Utility"}
  D9_0x0200:  {codename: m,   engine: "Manifest"}
  D10_0x0400: {codename: g,   engine: "Governance"}
  D11_0x0800: {codename: r,   engine: "Resource"}
  D12_0x1000: {codename: p,   engine: "Particle"}
  D13_0x2000: {codename: v,   engine: "Virtualization"}
  D14_0x4000: {codename: s,   engine: "Storage/Poly Ledger"}
  D15_0x8000: {codename: f,   engine: "Fixer"}

domain_rules:
  single_domain: "Exactly 1 bit set (common case)"
  cross_domain: "Multiple bits set (requires CRD-issued token)"
  no_wildcard: "Domain=0x0000 is invalid"
  no_implicit_inheritance: "D3 (Economy) ≠> D14 (Storage)"
```

### 1.3 ACTION Field (24 Capability Classes)

```yaml
action_bits:
  A0_0x00000001:  {name: view,      structural: false}
  A1_0x00000002:  {name: read,      structural: false}
  A2_0x00000004:  {name: create,    structural: false}
  A3_0x00000008:  {name: update,    structural: false}
  A4_0x00000010:  {name: delete,    structural: false}
  A5_0x00000020:  {name: execute,   structural: false}
  A6_0x00000040:  {name: transfer,  structural: false}
  A7_0x00000080:  {name: lock,      structural: false}
  A8_0x00000100:  {name: unlock,    structural: false}
  A9_0x00000200:  {name: approve,   structural: false}
  A10_0x00000400: {name: revoke,    structural: false}
  A11_0x00000800: {name: delegate,  structural: false}
  A12_0x00001000: {name: bind,      structural: true}
  A13_0x00002000: {name: unbind,    structural: true}
  A14_0x00004000: {name: sign,      structural: false}
  A15_0x00008000: {name: mint,      structural: true}
  A16_0x00010000: {name: burn,      structural: true}
  A17_0x00020000: {name: freeze,    structural: true}
  A18_0x00040000: {name: unfreeze,  structural: true}
  A19_0x00080000: {name: audit,     structural: false}
  A20_0x00100000: {name: configure, structural: false}
  A21_0x00200000: {name: register,  structural: false}
  A22_0x00400000: {name: emit,      structural: false}
  A23_0x00800000: {name: settle,    structural: true}
  
  A24_to_A31: RESERVED
```

**Key Insight**: Multi-bit allowed - token can grant `view | read | audit` without `create` or `update`

### 1.4 CONTROL Field (11 Execution Constraints)

```yaml
control_flags:
  C0_0x0001:  {name: require_tee,               desc: "Trusted Execution Environment required"}
  C1_0x0002:  {name: require_hsm,               desc: "Hardware Security Module required"}
  C2_0x0004:  {name: require_poly_ledger,       desc: "All mutations logged to Poly Ledger"}
  C3_0x0008:  {name: require_barrier,           desc: "Cross-barrier authority gate enforced"}
  C4_0x0010:  {name: offline_allowed,           desc: "Valid during network partition"}
  C5_0x0020:  {name: deterministic_only,        desc: "No non-deterministic ops"}
  C6_0x0040:  {name: high_value_only,           desc: "High-value transaction paths"}
  C7_0x0080:  {name: human_validation_required, desc: "Human approval required"}
  C8_0x0100:  {name: lease_bound,               desc: "Bound to active lease"}
  C9_0x0200:  {name: temporal_limit,            desc: "HLC window enforced"}
  C10_0x0400: {name: audit_mandatory,           desc: "Audit log mandatory"}
  
  C11_to_C15: RESERVED (for ARA-128)
```

---

## 🔬 Part 2: Formal Algebraic Model

### 2.1 Mathematical Foundation

```yaml
formal_definitions:
  domain_space: "D = P({d₀, d₁, ..., d₁₅})"  # Powerset of 16 bits
  action_space: "A = P({a₀, a₁, ..., a₂₃})"  # Powerset of 24 bits
  control_space: "C = P({c₀, c₁, ..., c₁₀})" # Powerset of 11 bits
  
  ara_token: "τ = (D_τ, A_τ, C_τ) ∈ D × A × C"
  
  authority_space: "ARA = D × A × C"
```

### 2.2 Partial Order (Lattice)

```yaml
partial_order:
  relation: "τ₁ ⊑ τ₂ iff D₁ ⊆ D₂ ∧ A₁ ⊆ A₂ ∧ C₁ ⊆ C₂"
  
  properties:
    reflexive: "τ ⊑ τ (every token covers itself)"
    antisymmetric: "τ₁ ⊑ τ₂ ∧ τ₂ ⊑ τ₁ ⟹ τ₁ = τ₂"
    transitive: "τ₁ ⊑ τ₂ ∧ τ₂ ⊑ τ₃ ⟹ τ₁ ⊑ τ₃"
    
  structure: "Partially ordered set (poset)"
```

### 2.3 Lattice Operations

```yaml
join_least_upper_bound:
  formula: "τ₁ ∨ τ₂ = (D₁ ∪ D₂, A₁ ∪ A₂, C₁ ∪ C₂)"
  bitmask: "mask₁ | mask₂"
  meaning: "Minimum token covering both τ₁ and τ₂"
  
meet_greatest_lower_bound:
  formula: "τ₁ ∧ τ₂ = (D₁ ∩ D₂, A₁ ∩ A₂, C₁ ∩ C₂)"
  bitmask: "mask₁ & mask₂"
  meaning: "Maximum token covered by both τ₁ and τ₂"
  use_case: "Delegation operator (parent ∧ grant)"
  
bounds:
  bottom: "⊥ = (∅, ∅, ∅) = 0x0000_0000_0000_0000"
  top: "⊤ = (D_full, A_full, C_full) = CRD-only maximum"
  
lattice_type: "Bounded distributive lattice"
```

### 2.4 Key Theorems

**Theorem 1: Distributive Lattice**
```yaml
distributive_property:
  statement: "τ₁ ∧ (τ₂ ∨ τ₃) = (τ₁ ∧ τ₂) ∨ (τ₁ ∧ τ₃)"
  proof: "Product of Boolean algebras is distributive"
  implication: "Composition is algebraically sound"
```

**Theorem 2: Anti-Escalation**
```yaml
anti_escalation:
  statement: "∀ τ₁, τ₂: op(τ₁, τ₂) ⊑ τ₁ ∨ τ₂"
  corollary: "τ_delegated = τ_parent ∧ τ_grant ⊑ τ_parent"
  implication: "Delegation never escalates authority"
  enforcement: "Structurally impossible to self-escalate"
```

**Theorem 3: Deterministic Evaluation**
```yaml
determinism:
  evaluation: "ALLOW iff (caller_mask & required_mask) == required_mask"
  complexity: "O(1) - single CPU instruction"
  termination: "Always terminates"
  state_free: "No external state required"
```

---

## 💡 Part 3: Why ARA Beats RBAC

```yaml
rbac_limitations:
  role_explosion:
    problem: "O(domains × actions × levels) roles"
    ara_solution: "Algebraic reduction via lattice"
    
  no_structural_awareness:
    problem: "freeze.cluster vs update.actor - same category"
    ara_solution: "Multi-dimensional encoding (DOMAIN × ACTION × CONTROL)"
    
  no_deterministic_order:
    problem: "No formal role A ⊑ role B without policy tables"
    ara_solution: "Subset lattice with canonical ordering"
    
  transport_leakage:
    problem: "Authority coupled to HTTP route / RPC endpoint"
    ara_solution: "Transport-independent bitmask tokens"

ara_advantages:
  deterministic_evaluation: true
  partial_order: true
  cross_domain_composition: "Native (bit union)"
  structural_awareness: true
  transport_independence: true
  machine_verifiable: true
  delegation_downgrade: "Bitwise AND mask"
  federation_scalable: true
  freeze_aware: true
  audit_entropy: "Low (single mask)"
```

**Comparison Table**:

| Property | RBAC | ARA-64 Bitmask |
|----------|------|----------------|
| Deterministic evaluation | No | Yes (bitwise AND) |
| Partial order | No | Yes (subset lattice) |
| Cross-domain composition | Manual | Native (bit union) |
| Structural awareness | No | Yes (CONTROL field) |
| Transport independence | No | Yes (registry layer) |
| Machine-verifiable | No | Yes |
| Delegation | Manual | Bitwise AND mask |
| Federation scalable | No | Yes |
| Freeze-aware | No | Yes (ACTION.freeze) |
| Audit entropy | High | Low (single mask) |

---

## 🎯 Part 4: Practical Examples

### Example 1: Finance Transfer (Economy Domain)

```yaml
use_case: Cross-cluster APA transfer with HSM requirement

token_construction:
  domain: D3 (Economy) = 0x0008
  action: transfer | lock | settle = 0x008000C0
  control: require_hsm | require_barrier = 0x000A
  
encoding:
  domain_shifted: 0x0008 << 48 = 0x0008_0000_0000_0000
  action_shifted: 0x008000C0 << 16 = 0x0000_8000_00C0_0000
  control: 0x000A
  
final_mask: 0x0008_8000_00C0_000A

interpretation:
  - Authority valid in Economy domain only
  - Can transfer funds, lock accounts, settle transactions
  - Requires HSM-backed keys
  - Cross-barrier authority checks enforced
```

### Example 2: Governance Vote

```yaml
use_case: DAO voting with human validation

token_construction:
  domain: D10 (Governance) = 0x0400
  action: view | execute | approve = 0x00000221
  control: human_validation_required | audit_mandatory = 0x0480
  
final_mask: 0x0400_0000_0221_0480

interpretation:
  - Governance domain only
  - Can view proposals, execute votes, approve decisions
  - Requires human approval before execution
  - All actions must be audited
```

### Example 3: Constitutional Freeze (CRD-only)

```yaml
use_case: System-wide freeze by Constitutional authority

token_construction:
  domain: D5 (Constitution) = 0x0020
  action: freeze = 0x00020000
  control: require_barrier | require_poly_ledger | audit_mandatory = 0x040C
  
final_mask: 0x0020_0002_0000_040C

interpretation:
  - Constitutional domain (highest authority)
  - Can freeze entire system
  - Requires barrier enforcement
  - Logged to immutable Poly Ledger
  - Mandatory audit trail
```

---

## 🔗 Part 5: Integration Points

### 5.1 With DNA Layer

```yaml
dna_ara_integration:
  dna_provides:
    - Target DNA capability vector
    - Profile constraints (core, governed, edge, audit)
    
  ara_consumes:
    - Capability requirements from DNA
    - Authority constraints per profile
    
  synthesis:
    - DNA profile "governed" → ARA requires strict CONTROL flags
    - DNA profile "edge" → ARA allows relaxed constraints
```

### 5.2 With RAC (Remote Actor Call)

```yaml
rac_ara_integration:
  rac_provides:
    - Cross-engine call mechanism
    - Transport-agnostic RPC
    
  ara_enforces:
    - Authority check before RAC invocation
    - Token propagation across cluster boundaries
    
  flow:
    1: Caller presents ARA token
    2: RAC validates token against target port
    3: If ALLOW → forward call with token
    4: Target engine re-validates token
```

### 5.3 With RAIC (Reality Actor Identity Commit)

```yaml
raic_ara_integration:
  raic_provides:
    - Actor identity commitment
    - Evidence chain
    
  ara_enforces:
    - CONTROL.require_raic flag check
    - RAIC token must be present if flag set
    
  combined_check:
    - ARA: Authority sufficient?
    - RAIC: Identity committed?
    - Both MUST pass for ALLOW
```

### 5.4 With NKC (North Korea Check) Constitutional Engine

```yaml
nkc_ara_integration:
  nkc_provides:
    - Constitutional boundary enforcement
    - Judicial pipeline
    
  ara_enforces:
    - Domain D5 (Constitution) requires NKC validation
    - Structural actions (freeze, mint, burn) → NKC review
    
  verdict_flow:
    - ARA check → ALLOW (authority sufficient)
    - NKC check → Verdict (Allow/Deny/RequireAction)
    - Final decision = ARA ∧ NKC
```

---

## 📐 Part 6: ARA-32 Legacy Compatibility

```yaml
ara32_spec:
  layout: |
    |31........24|23........16|15.........8|7..........0|
    |  ACTION    |   SCOPE    |   LEVEL    |   FLAGS    |
    
  migration_to_ara64:
    - ARA-32 embedded in ARA-64 ACTION field (bits 47-16)
    - Default DOMAIN = 0x0001 (actor domain)
    - Default CONTROL = 0x0000
    
  upgrade_formula:
    ara64_mask = (0x0001 << 48) | (ara32_mask << 16) | 0x0000
```

---

## 📊 Part 7: Implementation Guidelines

### 7.1 Token Issuance (CRD)

```python
def issue_ara64_token(
    domains: List[int],  # List of domain bits
    actions: List[int],  # List of action bits
    controls: List[int], # List of control bits
) -> int:
    domain_mask = reduce(or_, domains, 0)
    action_mask = reduce(or_, actions, 0)
    control_mask = reduce(or_, controls, 0)
    
    # Validation
    assert 0 < domain_mask <= 0xFFFF
    assert 0 < action_mask <= 0x00FFFFFF  # A24-A31 reserved
    assert 0 <= control_mask <= 0x07FF    # C11-C15 reserved
    
    # Assembly
    token = (domain_mask << 48) | (action_mask << 16) | control_mask
    
    return token
```

### 7.2 Authority Evaluation

```python
def evaluate_ara64(caller_mask: int, required_mask: int) -> bool:
    """
    O(1) deterministic authority check
    """
    return (caller_mask & required_mask) == required_mask
```

### 7.3 Delegation (Authority Downgrade)

```python
def delegate_ara64(parent_mask: int, grant_mask: int) -> int:
    """
    Delegation = Meet (AND) operation
    Result is always ⊑ parent (anti-escalation guaranteed)
    """
    delegated_mask = parent_mask & grant_mask
    
    # Structural guarantee: delegated ⊑ parent
    assert (delegated_mask & parent_mask) == delegated_mask
    
    return delegated_mask
```

---

*Continued in Part 8...*

*Total: ~2,500 lines comprehensive ARA specification*

*CSA - 2026-03-08*
