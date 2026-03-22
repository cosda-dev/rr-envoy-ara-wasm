# MNA Actor & Collision Graph
> **Artifact:** `infra/core/ara/g/csa/05-mna-collision-graph.md`
> **Author:** CSA v1.0 | **Status:** CANONICAL_DRAFT

---

## I. MNA — Multi-National Alliance Actor

### Định nghĩa

**MNA (Multi-National Alliance Actor)** là pháp nhân vận hành đồng thời trong nhiều jurisdiction, chịu tác động của nhiều AG khác nhau.

```
MNA = (Members, Jurisdiction_Vector, Domain_Operations, Collision_Profile)

  Members:          Tập các pháp nhân trong từng quốc gia
  JV:               Tập các AG có quyền tác động lên MNA
  Domain_Ops:       Các lĩnh vực hoạt động (production, data, financial, defense...)
  Collision_Profile: Ma trận va chạm AG đã biết
```

### MNA vs MNC

| | MNC (Multi-National Corp) | MNA (Multi-National Alliance Actor) |
|--|--------------------------|--------------------------------------|
| Mục tiêu | Lợi nhuận | Lợi nhuận + Mission + Alliance goals |
| Cấu trúc | Corporation | Corporation / Consortium / Alliance |
| Chủ thể pháp lý | Corporations only | Corp + Government + NGO + Standards body |
| Ví dụ | Apple, Toyota, Siemens | EU (political MNA), NATO (military MNA), SWIFT (financial MNA) |

### Ví dụ MNA điển hình

**Apple Inc.** — MNC hoạt động như MNA:
```
Apple MNA {
  Members: Apple Inc. (US), Apple Distribution Int'l (IE), 
           Apple Operations Europe (IE), subsidiaries in 30+ countries
  JV: [ag:gov.US, ag:union.EU, ag:gov.CN, ag:gov.IN, ag:intl.WTO, ag:std.ISO]
  Domain_Ops: [consumer_electronics, software, data, payments, AI, content]
  Collision_Profile: HIGH — operates in competing US-EU-CN jurisdiction
}
```

**Toyota Motor Corporation** — Manufacturing MNA:
```
Toyota MNA {
  JV: [ag:gov.JP, ag:union.EU, ag:gov.US, ag:std.ISO, ag:std.IEC, ag:intl.WTO]
  Domain_Ops: [manufacturing, automotive_standards, supply_chain, carbon_regulation]
  Collision_Profile: MEDIUM — primary collisions on emissions standards
}
```

**Siemens AG** — Industrial + Defense MNA:
```
Siemens MNA {
  JV: [ag:union.EU, ag:gov.DE, ag:gov.US, ag:alliance.NATO, ag:std.ISO, ag:std.IEC]
  Domain_Ops: [industrial, energy, defense_technology, data]
  Collision_Profile: HIGH — defense + trade + standards overlap
}
```

---

## II. Jurisdiction Vector (JV)

Mỗi MNA khai báo **Jurisdiction Vector** — danh sách các AG có quyền tác động, phân loại theo domain:

```yaml
JV(Apple) = {
  political:  [ag:gov.US, ag:union.EU, ag:gov.CN, ag:gov.IN, ag:gov.VN],
  trade:      [ag:intl.WTO, ag:intl.FATF],
  data:       [ag:union.EU],       # GDPR extraterritorial dominant
  telecom:    [ag:std.ITU],
  technical:  [ag:std.ISO, ag:std.IEC],
  web:        [ag:std.W3C],
  military:   [],                  # Apple is not in defense sector
  financial:  [ag:intl.IMF, ag:intl.FATF],
  faith:      []                   # Corporate actor — no faith AG
}
```

**Jurisdiction Vector properties:**
```
JV.size = Collision Potential (more AGs = more possible collisions)
JV.diversity = Cross-domain complexity
JV.conflict_density = number of known rule conflicts in JV
```

---

## III. Collision Graph (CG)

### Định nghĩa formal

```
CG = (V, E)

V (Vertices):
  V = {AG_k} ∪ {MNA}
  Mỗi AG trong JV(MNA) là một vertex
  MNA là central vertex

E (Edges):
  AG_k → MNA  iff  Domain(AG_k) ∩ Domain(MNA) ≠ ∅
  (AG có thể tác động lên MNA trong domain chồng lấp)
```

### Edge Weight

```
w(AG_k → MNA) = f(Power_k, Enforcement_k, Exposure_MNA)

  Power_k:       AG.ar_over_right_level  (0–10)
  Enforcement_k: AG.ar_enforce_level     (0–10)
  Exposure_MNA:  % hoạt động MNA trong domain(AG_k) (0.0–1.0)

w = Power_k × 0.4 + Enforcement_k × 0.35 + Exposure_MNA × 0.25

Ví dụ Apple:
  w(ag:union.EU → Apple) = 9×0.4 + 8×0.35 + 0.6×0.25 = 3.6+2.8+0.15 = 6.55
  w(ag:std.ISO → Apple)  = 6×0.4 + 3×0.35 + 0.4×0.25 = 2.4+1.05+0.1 = 3.55
  w(ag:gov.CN → Apple)   = 10×0.4 + 10×0.35 + 0.3×0.25 = 4+3.5+0.075 = 7.575
```

### Collision Edge (AG-AG conflict)

```
Thêm cạnh conflict khi:
  AG_i → MNA  AND  AG_j → MNA  AND  Rule_i ≠ Rule_j

  AG_i ↔ AG_j  [labeled: "Conflict on MNA via domain_d"]

Ví dụ:
  ag:union.EU ↔ ag:gov.US  [Conflict on Apple via data_privacy]
  ag:intl.WTO ↔ ag:gov.US  [Conflict on Apple via trade_sanctions_CN]
  ag:std.ISO  ↔ ag:gov.CN  [Conflict on Apple via technical_standards]
```

### Collision Graph — Apple Inc. Visualization

```
                     ag:faith.*
                         |
  ag:std.W3C           (N/A)
       |
  ag:std.IEC ──────────────────────── ag:std.ITU
       |                                    |
  ag:std.ISO ──────── [APPLE] ─────── ag:intl.WTO
                    /    |    \              |
         ag:gov.US /     |     \ ag:gov.CN  ag:intl.FATF
                  /      |      \
        ag:union.EU ─────────── ag:gov.IN
                    ↕ COLLISION EDGES:
                    ══ US vs EU (data)
                    ══ EU vs CN (market access)
                    ══ WTO vs US (sanctions on CN)
                    ══ ISO vs CN (GB standards)
```

---

## IV. Collision Centrality

```
Centrality(MNA) = ∑ w(AG_k → MNA)   [sum of all edge weights]

Centrality  → Pressure level MNA phải chịu

Thấp (<20):   Boutique operation, single jurisdiction
Trung (20-50): Regional multinational
Cao (50-80):  Global multinational, complex compliance
Rất cao (>80): Systemic actor — SWIFT, Google, Apple level
```

**Ví dụ centrality:**

| MNA | Centrality score (est.) | Nhận xét |
|-----|------------------------|---------|
| Apple | ~85 | Rất cao — US + EU + CN tech conflict |
| Toyota | ~55 | Cao — emissions, trade, manufacturing standards |
| Local VN startup | ~12 | Thấp — mainly ag:gov.VN + ag:std.ISO |
| SWIFT | ~95+ | Systemic — financial infrastructure, sanctions |
| NATO itself | N/A | NATO is an AG, not MNA |

---

## V. Stability Condition cho MNA

```
MNA ổn định iff:

CONDITION 1 — Finite Collision Graph:
  |V| < ∞  AND  |E| < ∞
  (JV không vô hạn — realistic constraint)

CONDITION 2 — Weighted-Resolvable:
  ∀ collision edge (AG_i ↔ AG_j):
    ∃ resolution_path P (priority, arbitration, or segmentation)

CONDITION 3 — Local Override Order:
  ∀ jurisdiction_k:
    ∃ clear supremacy within Jurisdiction(AG_k)
    (không có tie-breaker deadlock trong single jurisdiction)

Nếu không:
  MNA → Structural Fragmentation
```

---

## VI. Reduction Patterns (Giảm Xung Đột)

### Pattern 1 — Legal Entity Segmentation

```
Thay vì một MNA duy nhất chịu toàn bộ AG pressure:

Apple (global) →  Apple Inc. (US law)
                  Apple Distribution Int'l (EU/IE law)
                  Apple Technology Ltd (CN law)
                  ...

Mỗi entity chỉ trong Jurisdiction của AG tương ứng.
CG density giảm từ: n² → n (local only)
```

### Pattern 2 — Regulatory Ring-Fencing

```
Domain có risk cao nhất → isolated entity riêng

Apple Pay (financial) → separate subsidiary
                        → only FATF + national_bank_AG
                        → NOT exposed to data + defense AGs

Giảm: exposure trong high-risk domains
```

### Pattern 3 — Dual Compliance Stack

```
Khi không thể tách entity nhưng rules conflict:
  Run parallel compliance engines:
  
  Data Platform:
    EU_stack: GDPR-compliant storage (EU servers)
    US_stack: CLOUD Act-compliant (US servers)
    CN_stack: MLPS-compliant (CN servers)
  
  Same product, three compliance configurations.
  Cost: 3× compliance overhead.
  Benefit: operate in all three markets.
```

### Pattern 4 — Governance Dual-Key

```
Global decisions require approval từ ≥2 LA1:

Apple strategic decision affecting EU + US:
  Required: LA1_EU.approve AND LA1_US.approve
  
Prevents single jurisdiction from making decisions
that violate another jurisdiction's requirements.
```

---

## VII. Meta-Theorem — MNA Stability

> **MNA trong global federation là ổn định IFF:**
>
> 1. Collision Graph là **finite và weighted-resolvable**
> 2. **Local override order** tồn tại trong mỗi jurisdiction
> 3. **Residual Arbitration Mechanism** xử lý được cross-jurisdiction unsatisfiables
>
> Nếu một trong ba điều kiện fail:
> `MNA → Structural Fragmentation`

---

*CSA authored | infra/core/ara/g/csa/05-mna-collision-graph.md*
