# HKT-Lite — Governance
> Artifact: `06-governance.md` | Layer: Governance | Status: CANONICAL_DRAFT

---

## Tổng quan Governance Model

HKT-Lite áp dụng mô hình quản trị **HI-Sovereign với AIA Advisory**:

```
HI (Human Intelligence)
  └─ Sovereign Authority (quyền tối thượng)
  └─ Veto power trên mọi canonization
  └─ Can override any AIA decision

AIA (AI Actors: Trae, Claude, Cursor...)
  └─ Advisory role
  └─ Reputation-weighted voting
  └─ Cannot exceed authority mask
  └─ Cannot force canonization without HI
```

---

## 5.1 Multi-Actor Merge Protocol (MAKMP)

### Mục đích
Hợp nhất tri thức từ nhiều actor (HI + AIA experts) một cách có kiểm soát.

### Conflict Types

| Type | Mô tả | Resolution |
|------|-------|------------|
| Semantic | Hai particles có ý nghĩa mâu thuẫn | Weighted vote + HI override |
| Structural | Incompatible dependency graphs | Graph reconciliation |
| Authority | Actor vượt authority mask | Reject offending particle |
| Temporal | Race condition trong updates | Version vector resolution |

### Merge Process

```
Step 1 — State Collection
  Thu thập versioned graph state từ tất cả actors

Step 2 — Conflict Detection
  So sánh particle sets → identify conflicts
  Classify conflict type

Step 3 — Conflict Resolution
  Semantic conflict:
    → Trigger AIA weighted vote
    → If no consensus: HI override required

  Structural conflict:
    → Run graph reconciliation algorithm
    → Detect and break cycles

  Authority conflict:
    → Automatic rejection of unauthorized particles
    → Log violation

Step 4 — Merge Commit
  → Apply resolved state to SDME
  → Log merge event to MLB
  → Update KGI edges
```

### Merge Commit Record
```json
{
  "merge_id": "<uuid>",
  "timestamp": "...",
  "participants": ["hi.t3g", "aia.trae", "aia.claude"],
  "conflicts_detected": 3,
  "conflicts_resolved": 3,
  "resolution_method": "weighted_vote",
  "hi_override_count": 0,
  "final_state_hash": "<sha256>"
}
```

---

## 5.2 Reputation-Weighted AIA Model

### Mục đích
Cân bằng ảnh hưởng của các AIA trong quá trình merge và canonization dựa trên **thành tích đóng góp**.

### Score Components

```yaml
actor_score:
  contribution_score:
    weight: 0.40
    factors:
      - total_particles_canonized
      - domain_coverage_breadth
      - consistency_with_canon

  accuracy_score:
    weight: 0.35
    factors:
      - prediction_success_rate
      - spec_correctness_validated_by_hi
      - zero_rollback_record

  conflict_penalty:
    weight: -0.25
    factors:
      - authority_violations
      - cycle_introductions
      - rejected_merge_proposals

  domain_expertise:
    weight: 0.20
    factors:
      - particles_in_domain / total_domain_particles
```

### Vote Calculation
```
actor_vote_weight = normalize(actor_score) × domain_expertise_factor

Quorum threshold: Σ(vote_weights) ≥ 0.67
```

### Quan trọng

> **Authority Separation:** Reputation score ảnh hưởng đến **trọng số phiếu bầu** của AIA, nhưng **KHÔNG** mở rộng authority mask của họ.
>
> HI luôn có quyền **phủ quyết** (sovereign veto) bất kể trọng số AIA.

---

## 5.3 HI Sovereignty & Quorum

### HI là thẩm quyền tối cao

```yaml
hi_powers:
  - seal_any_particle: true
  - override_any_aia_vote: true
  - create_think_branch: exclusive
  - modify_rc_axioms: exclusive
  - revoke_aia_authority: true
  - emergency_freeze: true
```

### Quorum Requirements

| Action | Requirement |
|--------|-------------|
| Particle → canonical | HI seal OR AIA quorum ≥ 0.67 |
| Create Think Branch | HI seal ONLY |
| Modify RC structure | HI seal ONLY |
| Cross-civilization bridge | HI seals from both civilizations |
| FRBE write (C-block) | Requires canonical status first |
| Emergency freeze shard | HI only |

### HI Seal Protocol

```
HI Seal = cryptographic signature of:
  - particle_id (content hash)
  - timestamp
  - authority_context (which RC domain)
  - seal_scope (single / domain / global)

Stored in particle header:
  seals:
    - by: "hi.t3g"
      timestamp: "..."
      signature: "<ed25519>"
      scope: "domain:infra.storage"
```

### Quorum-Only Canonization

Trong trường hợp HI unavailable, quorum AIA có thể canonize một particle NẾU:

```
Conditions:
1. Σ(AIA vote weights) ≥ 0.67
2. Zero conflict_penalty actors in quorum
3. Stability period: ≥ 72h (extended vs HI-seal: 0h)
4. Domain experts present: ≥ 2 actors với domain_expertise > 0.5
5. No authority violations in past 30 days (any quorum member)

Result: Provisional canon (upgradeable to HI-sealed canon later)
```
