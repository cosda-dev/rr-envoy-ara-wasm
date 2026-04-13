# A1 Wrapper Architecture cho MNA
> **Artifact:** `infra/core/ara/g/csa/06-a1-wrapper-mna.md`
> **Author:** CSA v1.0 | **Status:** CANONICAL_DRAFT

---

## I. Mục tiêu Thiết kế

A1 Wrapper cho MNA phải:

```
1. Hấp thụ va chạm đa chủ quyền (collision absorption)
2. Không phá vỡ Ownership × Liability invariance
3. Không gom toàn bộ chủ quyền vào một thực thể
4. Ring-fence liability theo từng jurisdiction
5. Cung cấp escalation path khi collision unsatisfiable
```

**Nguyên tắc cốt lõi — Không tồn tại Single Global A1:**

```
∄ A1_global: Override(AG_i, AG_j) for independent sovereigns AG_i, AG_j

→ A1 wrapper cho MNA phải PHÂN MẢNH CÓ KIỂM SOÁT
→ Fragmentation structured, không phải chaotic
```

---

## II. Kiến trúc 4 Tầng

```
                    [AG_EU]  [AG_US]  [AG_CN]  [AG_VN]
                       │        │        │        │
                       ↓        ↓        ↓        ↓
┌──────────────────────────────────────────────────────────────┐
│  LAYER 3: GA1 — Global Meta A1                              │
│  (Risk Allocator · Jurisdiction Resolver · Capital Buffer)  │
│  AID: A1:GA1:GLOBAL:<MNA-ID>:<Tier>:vX                     │
└──────────────────────┬───────────────────────────────────────┘
                       │ Coordinates (does NOT operate directly)
         ┌─────────────┼─────────────┐
         ↓             ↓             ↓
┌────────────────┐ ┌──────────────┐ ┌────────────────┐
│ LAYER 2: RA1   │ │   RA1_ASEAN  │ │  RA1_OTHER     │
│ (EU Region)    │ │              │ │                │
│ Harmonization  │ │              │ │                │
└───────┬────────┘ └──────┬───────┘ └───────┬────────┘
        │                 │                  │
   ┌────┴───┐        ┌────┴───┐         ┌───┴────┐
   ↓        ↓        ↓        ↓         ↓        ↓
┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐
│ LA1  │ │ LA1  │ │ LA1  │ │ LA1  │ │ LA1  │ │ LA1  │
│ DE   │ │ FR   │ │ VN   │ │ SG   │ │ US   │ │ CN   │
└──┬───┘ └──┬───┘ └──┬───┘ └──┬───┘ └──┬───┘ └──┬───┘
   │        │        │        │         │        │
┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐
│ OE   │ │ OE   │ │ OE   │ │ OE   │ │ OE   │ │ OE   │
│ GmbH │ │ SAS  │ │ VN   │ │ PTE  │ │ Inc. │ │ Ltd  │
└──────┘ └──────┘ └──────┘ └──────┘ └──────┘ └──────┘
  LAYER 0: Operating Entities (local legal entities)
```

---

## III. Layer 0 — Operating Entity (OE)

**Định nghĩa:** Pháp nhân địa phương hoạt động trực tiếp trong jurisdiction.

```
OE_k = {
  legal_form: LLC | GmbH | Pte Ltd | JSC | ...  (jurisdiction-specific)
  jurisdiction: AG_k,
  operations: Domain_Ops ∩ Jurisdiction(AG_k),
  liability: LOCAL — không lan sang OE ở jurisdictions khác
}
```

**Invariant:**

```
OE_k ⊂ Jurisdiction(AG_k)

Ví dụ:
  Apple GmbH (DE) ⊂ Jurisdiction(ag:union.EU)
  Apple Inc. (US) ⊂ Jurisdiction(ag:gov.US)
  Apple Technology Ltd (CN) ⊂ Jurisdiction(ag:gov.CN)
```

**Design rule:** OE không nắm giữ global assets. Global IP, global capital nằm ở tầng cao hơn (GA1 level). OE chỉ nắm:
- Local contracts
- Local employees
- Local regulatory compliance obligations

---

## IV. Layer 1 — Local A1 Wrapper (LA1)

**Định nghĩa:** Compliance + liability absorber tại cấp quốc gia.

```
LA1_k = {
  aid:               A1:LA1:<ISO3166>:<LegalEntityID>:<RegClass>:vX,
  bound_ag:          [AG_k],            # AG_k là primary
  compliance_engine: local_rule_set_k,
  liability_scope:   LOCAL_ONLY,
  capital_buffer:    min_required_by_AG_k,
  cross_liability:   false              # LA1_k liability KHÔNG lan sang LA1_j
}
```

**LA1 Chức năng:**

| Chức năng | Mô tả |
|-----------|-------|
| `bind_ar_enforce` | Nhận và comply với AR_ENFORCE từ AG_k |
| `local_compliance` | Chạy compliance check theo rule_set_k |
| `liability_absorb` | Ring-fence liability trong jurisdiction |
| `escalate_collision` | Nếu collision unsatisfiable → escalate lên RA1 |
| `report_to_ra1` | Báo cáo định kỳ lên RA1 (nếu có) hoặc GA1 |

**LA1 Constraint cứng:**

```
LA1 KHÔNG ĐƯỢC:
  1. Conflict trực tiếp với AG_k          (sẽ bị AR_ENFORCE)
  2. Transfer liability sang LA1_j        (cross-liability)
  3. Override decisions của GA1 về capital allocation
  4. Bypass RA1 escalation path
```

---

## V. Layer 2 — Regional A1 (RA1)

**Định nghĩa:** Harmonization wrapper trong một khối đa quốc gia.

```
RA1_region = {
  aid:              A1:RA1:<RegionCode>:<AggregationID>:<Scope>:vX,
  member_la1:       [LA1_k | k ∈ region],
  harmonized_rules: rule_set_harmonized,
  conflict_matrix:  {AG_i ↔ AG_j → resolution_rule},
  compliance_scope: regions_shared_domains
}
```

**RA1_EU ví dụ:**

```yaml
A1:RA1:EU:APPLE-CLUSTER-01:Trade+Data+Competition:v2

member_la1: [LA1_DE, LA1_FR, LA1_IE, LA1_NL, ...]
harmonized_rules:
  data: GDPR_v4
  trade: EU_Single_Market_rules
  competition: EU_Competition_Law
  AI: EU_AI_Act_v1

conflict_matrix:
  - conflict: ag:gov.US(CLOUD_Act) ↔ ag:union.EU(GDPR)
    resolution: eu_data_stays_in_eu_servers
    cross_border_data_flow: adequacy_decision_required

  - conflict: ag:intl.WTO(free_trade) ↔ ag:union.EU(Carbon_Border)
    resolution: CBAM_mechanism (Carbon Border Adjustment)
```

**RA1 Chức năng:**

| Chức năng | Mô tả |
|-----------|-------|
| `harmonize` | Chuẩn hóa compliance report từ các LA1 |
| `intra_region_resolve` | Giải xung đột TRONG khối (LA1_i ↔ LA1_j) |
| `cross_region_escalate` | Xung đột NGOÀI khối → escalate lên GA1 |
| `unified_reporting` | Báo cáo tổng hợp cho AG (EU Commission) |

**RA1 = ∪ LA1_i (same region) về compliance scope:**

```
RA1_EU.coverage = LA1_DE ∪ LA1_FR ∪ LA1_IE ∪ ... ∪ LA1_27

Nhưng RA1 KHÔNG = sum of LA1 liabilities:
  RA1 không tạo ra liability mới
  RA1 chỉ harmonize, không absorb
```

---

## VI. Layer 3 — Global Meta A1 (GA1)

**Định nghĩa:** Tầng chiến lược — risk allocator và arbitrator toàn cầu.

```
GA1 = {
  aid:                 A1:GA1:GLOBAL:<MNA-ID>:<SystemicTier>:vX,
  jurisdiction_vector: full JV of MNA,
  capital_buffer:      ≥ residual_risk_sum,
  arbitration_protocol: defined,
  sovereign_conflict_registry: CollisionGraph
}
```

**GA1 KHÔNG:**
- Override AG trực tiếp (không thể)
- Vận hành trực tiếp các hoạt động
- Nằm trong jurisdiction của bất kỳ AG nào

```
GA1 ∉ Jurisdiction(AG_k) for any single AG_k
GA1 có thể bị áp lực bởi AG_k nhưng không bị governed
```

**GA1 Chức năng:**

| Chức năng | Mô tả |
|-----------|-------|
| `risk_allocate` | Phân bổ residual risk về đúng LA1/RA1 |
| `resolve_collision` | Xử lý cross-region unsatisfiable collisions |
| `capital_firewall` | Quản lý capital buffer cho systemic risk |
| `ownership_rebalance` | Tái cơ cấu ownership khi AG_k thay đổi rule |
| `exit_coordinate` | Điều phối rút khỏi market khi unsatisfiable |

**GA1 Conflict Resolution Flow:**

```
1. LA1_i HOẶC RA1_region → escalate collision

2. GA1.check: ∃ resolution_path?
   YES → apply: [priority | arbitration | segmentation]
   NO  → proceed to restructure

3. Nếu unsatisfiable:
   Option A: Restructure ownership (tách OE)
   Option B: Market segmentation (rút khỏi conflicting domain)
   Option C: Exit jurisdiction (close LA1_k, wind down OE_k)
```

---

## VII. Collision Absorption Mechanism — 3 Bước

### Bước 1 — Domain Isolation

```
Phát hiện: AG_i ↔ AG_j trên Actor X, domain_d

Tách hoạt động:
  Operation(X) → Operation_i(domain_d_i) ∪ Operation_j(domain_d_j)

  Ví dụ EU-US data conflict:
    Apple_data_EU: runs on EU servers, GDPR-compliant LA1_IE
    Apple_data_US: runs on US servers, CLOUD-Act-compliant LA1_US
    No cross-transfer without adequacy decision
```

### Bước 2 — Liability Ring-Fencing

```
Liability(Operation_i) → LA1_i   (stays in EU)
Liability(Operation_j) → LA1_j   (stays in US)

NO cross-liability:
  LA1_EU lawsuit ≠ exposes LA1_US assets
  LA1_CN fine ≠ drains LA1_EU capital

Capital Firewall:
  Each LA1_k maintains minimum capital buffer per AG_k requirement
  GA1 holds additional systemic buffer
```

### Bước 3 — Residual Conflict Escalation

```
IF Unsatisfiable(Rule_i, Rule_j):

  Step 3a: GA1.evaluate_options()
    Option 1: Domain Segmentation → can we separate?
    Option 2: Timing staggering → apply rule_i now, rule_j in different time window?
    Option 3: Entity Restructure → create separate entity for conflicting domain?
    Option 4: Market Exit → exit jurisdiction k if cost > benefit?

  Step 3b: HI.sovereign.decide()  ← Human decision required
    (GA1 prepares options, HI makes final call)

  Step 3c: Execute chosen option
    MLB logs the collision resolution
    All affected LA1/RA1 updated
```

---

## VIII. Wrapper Invariance Condition

**Hệ ổn định khi:**

```
INVARIANT 1 — Local Ownership-Liability Balance:
  ∀ jurisdiction k:
    Ownership(LA1_k) = Liability(LA1_k)
  (cân bằng CỤC BỘ, không phải toàn cầu)

INVARIANT 2 — No RA1 Liability Creation:
  RA1.liability_net_new = 0
  RA1 only redistributes, not creates

INVARIANT 3 — GA1 Capital Adequacy:
  GA1.capital_buffer ≥ Σ ResidualRisk(LA1_k)
  (GA1 phải đủ vốn để cover worst-case residual)

INVARIANT 4 — Escalation Path Completeness:
  ∀ collision: ∃ escalation path → GA1
  (không có collision nào bị "stuck" tại LA1 level)
```

---

## IX. Anti-Collision Design Patterns

### Pattern A — Jurisdiction Sharding

```
MNA = {Shard_1 ⊂ Jurisdiction(AG_1), 
       Shard_2 ⊂ Jurisdiction(AG_2), ...}

Mỗi shard hoàn toàn độc lập về pháp lý.
AG_1 cannot reach into Shard_2.
```

### Pattern B — Compliance Virtualization

```
Mỗi thị trường có compliance rule engine riêng:
  VN_compliance_engine:  [ag:gov.VN rules]
  EU_compliance_engine:  [ag:union.EU rules]
  CN_compliance_engine:  [ag:gov.CN rules]

Không share rule engine giữa các market.
Mỗi OE nhìn thấy chỉ compliance engine của mình.
```

### Pattern C — Governance Dual-Key

```
Global decisions affecting ≥2 jurisdictions:
  REQUIRE approval từ ≥2 LA1 (qualified majority)

Ví dụ: Product launch affecting EU + US
  LA1_EU.approve = required
  LA1_US.approve = required
  → Prevents one jurisdiction from forcing decision
    that violates another's AG requirements
```

---

*CSA authored | infra/core/ara/g/csa/06-a1-wrapper-mna.md*
