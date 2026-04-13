# APV Model & Global Power Topology (GPT)
> **Artifact:** `infra/core/ara/g/csa/11-apv-gpt.md`
> **Author:** CSA v1.0 | **Status:** CANONICAL_DRAFT
> **Phụ thuộc:** `09-ars-crd.md`, `10-ars-schema.yaml`

---

## I. Từ ARS → APV: Tại sao cần vector 8 trục?

`ARS` có 14 quyền chi tiết — phù hợp cho legal analysis.
Nhưng để **tính collision intensity**, **so sánh AG**, và **thiết kế A1 wrapper** cần một không gian chiếu ngắn gọn hơn.

**APV (Authority Power Vector)** là projection của ARS vào 8 trục **orthogonal**, mỗi trục đại diện cho một **chiều quyền lực độc lập**.

```
ARS (14 quyền chi tiết)  →  APV (8 trục ortho)
  AR_LEGISLATE  ─────────────────→  L
  AR_INTERPRET  ─────────────────→  I
  AR_ENFORCE + AR_SANCTION  ────→  E  (bình quân gia quyền)
  AR_OVER_RIGHT + AR_REVOKE  ──→  O  (max)
  AR_JURISDICT + AR_EXTRATERR ─→  J  (tổng hợp)
  AR_TAX + AR_FREEZE + AR_LIC ─→  C  (bình quân)
  AR_DEFINE_STANDARD ──────────→  S
  AR_EXCLUDE_MEM + AR_NORM ───→  G  (max)
```

---

## II. APV — 8 Trục Chuẩn

```
APV(AG_k) = (L, I, E, O, J, C, S, G)

  L — Legislative Power     AR_LEGISLATE
  I — Interpretive Power    AR_INTERPRET
  E — Enforcement Power     max(AR_ENFORCE, AR_SANCTION)
  O — Override Power        max(AR_OVER_RIGHT, AR_REVOKE_EXISTENCE)
  J — Jurisdiction Reach    AR_JURISDICT × (1 + AR_EXTRATERRITORIAL) / 2
  C — Economic Control      (AR_TAX + AR_FREEZE + AR_LICENSE) / 3
  S — Standard-Setting      AR_DEFINE_STANDARD
  G — Symbolic/Legitimacy   max(AR_EXCLUDE_MEMBERSHIP, AR_NORMATIVE_OVERRIDE)

Mỗi trục ∈ [0.0, 1.0]
Không gian APV = [0,1]^8
```

### II.1 Định nghĩa công thức chính xác

```
L(AG) = ARS[AR_LEGISLATE]

I(AG) = ARS[AR_INTERPRET]

E(AG) = max(ARS[AR_ENFORCE], ARS[AR_SANCTION])

O(AG) = max(ARS[AR_OVER_RIGHT], ARS[AR_REVOKE_EXISTENCE])

J(AG) = (ARS[AR_JURISDICT] + ARS[AR_EXTRATERRITORIAL]) / 2
        # Bình quân geographic + extraterritorial reach

C(AG) = (ARS[AR_TAX] + ARS[AR_FREEZE] + ARS[AR_LICENSE]) / 3

S(AG) = ARS[AR_DEFINE_STANDARD]

G(AG) = max(ARS[AR_EXCLUDE_MEMBERSHIP], ARS[AR_NORMATIVE_OVERRIDE])
```

---

## III. Canonical APV Registry

```
                L     I     E     O     J     C     S     G
                ─────────────────────────────────────────────
ag:gov.VN      (1.0,  0.85, 1.0,  1.0,  0.70, 0.85, 0.30, 0.50)
ag:gov.US      (1.0,  0.9,  0.95, 0.95, 0.95, 0.95, 0.40, 0.30)
ag:gov.CN      (1.0,  0.85, 1.0,  1.0,  0.75, 0.90, 0.40, 0.25)
ag:gov.IN      (1.0,  0.85, 0.95, 0.95, 0.65, 0.80, 0.30, 0.35)
ag:union.EU    (0.9,  0.85, 0.8,  0.7,  0.90, 0.75, 0.70, 0.30)
ag:alliance.NATO(0.2, 0.2,  0.95, 0.6,  0.50, 0.30, 0.20, 0.40)
ag:intl.WTO    (0.6,  0.7,  0.55, 0.5,  0.45, 0.35, 0.40, 0.50)
ag:intl.IMF    (0.5,  0.5,  0.6,  0.7,  0.40, 0.60, 0.30, 0.30)
ag:intl.FATF   (0.3,  0.3,  0.5,  0.4,  0.40, 0.30, 0.30, 0.80)
ag:std.ISO     (0.2,  0.3,  0.1,  0.0,  0.20, 0.23, 0.95, 0.70)
ag:std.IEC     (0.2,  0.3,  0.1,  0.0,  0.20, 0.23, 0.95, 0.70)
ag:std.ITU     (0.3,  0.3,  0.2,  0.1,  0.30, 0.27, 0.95, 0.60)
ag:std.W3C     (0.1,  0.2,  0.1,  0.0,  0.05, 0.10, 0.90, 0.50)
ag:pro.FIFA    (0.3,  0.3,  0.65, 0.5,  0.20, 0.07, 0.20, 0.90)
ag:intl.WHO    (0.4,  0.5,  0.4,  0.3,  0.30, 0.10, 0.50, 0.50)
ag:faith.ISLAM (0.5,  0.7,  0.35, 0.3,  0.0,  0.00, 0.20, 0.95)
ag:faith.CHRIST(0.4,  0.6,  0.25, 0.25, 0.0,  0.00, 0.20, 0.85)
ag:faith.HINDU (0.4,  0.5,  0.25, 0.2,  0.0,  0.00, 0.15, 0.80)
```

---

## IV. APV Operations — Đại Số Vector

### IV.1 Euclidean Norm (Tổng quyền lực)

```
||APV(AG)|| = √(L² + I² + E² + O² + J² + C² + S² + G²)

Ý nghĩa: Tổng quyền lực tuyệt đối của AG.

Ví dụ:
  ||APV(ag:gov.US)||  = √(1² + 0.9² + 0.95² + 0.95² + 0.95² + 0.95² + 0.4² + 0.3²)
                      ≈ √(1 + 0.81 + 0.9 + 0.9 + 0.9 + 0.9 + 0.16 + 0.09) = √5.66 ≈ 2.38

  ||APV(ag:std.ISO)||  = √(0.04+0.09+0.01+0+0.04+0.053+0.9+0.49) ≈ √1.64 ≈ 1.28

Sovereign Govs: ||APV|| ≈ 2.3–2.5
Standards AGs:  ||APV|| ≈ 1.2–1.4
Faith AGs:      ||APV|| ≈ 1.1–1.3
```

### IV.2 Domain-Weighted APV

Mỗi domain `d` có relevance vector `R_d ∈ [0,1]^8`:

```
APV(AG, d) = APV(AG) ⊙ R_d   (element-wise product)

Domain relevance vectors R_d:

  data_privacy:  R = (0.8, 0.7, 0.6, 0.7, 0.9, 0.3, 0.2, 0.1)
                      L    I    E    O    J    C    S    G
                 (Legislative + Extraterritorial dominant)

  military:      R = (0.1, 0.1, 1.0, 0.8, 0.7, 0.3, 0.1, 0.2)
                 (Enforcement dominant)

  technical_std: R = (0.3, 0.3, 0.2, 0.1, 0.3, 0.3, 1.0, 0.5)
                 (Standard-setting dominant)

  financial:     R = (0.6, 0.5, 0.6, 0.7, 0.5, 1.0, 0.3, 0.2)
                 (Economic control dominant)

  trade:         R = (0.7, 0.7, 0.6, 0.6, 0.7, 0.6, 0.3, 0.2)
                 (Legislative + Jurisdiction balanced)

  culture_faith: R = (0.3, 0.4, 0.2, 0.2, 0.1, 0.1, 0.2, 1.0)
                 (Symbolic/Legitimacy dominant)
```

**Domain APV Score:**

```
DomainScore(AG, d) = APV(AG, d) · R_d  =  Σ_i APV_i × R_d_i

Ví dụ:
  DomainScore(ag:union.EU, data_privacy):
    = 0.9×0.8 + 0.85×0.7 + 0.8×0.6 + 0.7×0.7 + 0.9×0.9 + 0.75×0.3 + 0.7×0.2 + 0.3×0.1
    = 0.72 + 0.595 + 0.48 + 0.49 + 0.81 + 0.225 + 0.14 + 0.03
    = 3.49 / 8 = 0.436 (normalized)

  DomainScore(ag:gov.US, data_privacy):
    = 1×0.8 + 0.9×0.7 + 0.95×0.6 + 0.95×0.7 + 0.95×0.9 + 0.95×0.3 + 0.4×0.2 + 0.3×0.1
    = 0.8 + 0.63 + 0.57 + 0.665 + 0.855 + 0.285 + 0.08 + 0.03
    = 3.915 / 8 = 0.489
```

### IV.3 Dominance Relation

```
AG_i ≻_d AG_j  (AG_i dominates AG_j in domain d) iff:

  ∀ k: APV_i(k) × R_d(k) ≥ APV_j(k) × R_d(k)
  ∃ k: APV_i(k) × R_d(k) > APV_j(k) × R_d(k)

PROOF — No Global Total Order:
  ag:gov.US ≻_military? ag:union.EU   [E_US=0.95 > E_EU=0.8] ✓
  ag:union.EU ≻_data? ag:gov.US       [J_EU×R_J=0.81 > J_US×R_J=0.855] ✗
                                       [L_EU×R_L=0.72 vs L_US×R_L=0.8] ✗

  → NEITHER dominates the other globally
  → Only domain-specific partial orders exist
```

### IV.4 Collision Intensity Formula

```
Collision_Intensity(AG_i, AG_j, d) = 
  Σ_k |APV_i(k) × R_d(k) - APV_j(k) × R_d(k)| × Exposure_MNA(d)

  k iterates over 8 axes
  R_d = domain relevance for axis k
  Exposure_MNA(d) = fraction of MNA operations in domain d

Tổng collision:
  TCI(AG_i, AG_j) = Σ_d CI(AG_i, AG_j, d) × w_d
  (w_d = domain weight based on MNA's business mix)
```

**Ví dụ Apple — EU vs US trên data_privacy:**

```
CI(EU, US, data_privacy) =
  |0.72 - 0.80| × 0.8 +    (L dimension)
  |0.595 - 0.63| × 0.7 +   (I)
  |0.48 - 0.57| × 0.6 +    (E)
  |0.49 - 0.665| × 0.7 +   (O)
  |0.81 - 0.855| × 0.9 +   (J — EU extraterritorial vs US extraterritorial)
  |0.225 - 0.285| × 0.3 +  (C)
  |0.14 - 0.08| × 0.2 +    (S)
  |0.03 - 0.03| × 0.1      (G)

= 0.064 + 0.0245 + 0.054 + 0.1225 + 0.0405 + 0.018 + 0.012 + 0
= 0.336 (raw score)

× Exposure_Apple(data_privacy) = 0.7 (Apple heavily exposed)
→ CI = 0.235 — HIGH collision intensity
```

---

## V. Global Power Topology (GPT)

### V.1 Định nghĩa không gian

```
G = (V, E, W)

V = {AG_i}  (vertices = AG entities)
E = authority relations between AGs
W = APV-derived edge weights

Mỗi AG có:
  APV_i = (L, I, E, O, J, C, S, G)
  D_i ⊂ {Data, Trade, Military, Finance, Telecom, Culture, Tech, ...}
```

### V.2 Ba loại cạnh trong GPT

**Cạnh 1 — Supremacy Edge** (có hướng):

```
AG_i →^d AG_j  iff  DomainScore(AG_i, d) > DomainScore(AG_j, d) + threshold

Nghĩa: AG_i có thẩm quyền cao hơn AG_j trong domain d
Threshold = 0.05 (để tránh noise trong sự khác biệt nhỏ)

Ví dụ:
  ag:std.ITU →^telecom ag:gov.VN   [DomainScore(ITU, telecom) >> DomainScore(VN, telecom)]
  ag:alliance.NATO →^military ag:union.EU  [E_NATO=0.95 >> E_EU=0.8 in military]
```

**Cạnh 2 — Overlap Edge** (không hướng):

```
AG_i ↔ AG_j  iff  D_i ∩ D_j ≠ ∅

Nghĩa: Hai AG cùng hoạt động trong ít nhất một domain
       → Potential collision zone

Ví dụ:
  ag:union.EU ↔ ag:gov.US    [D_EU ∩ D_US = {data, trade, competition, ...}]
  ag:std.ISO ↔ ag:union.EU   [D_ISO ∩ D_EU = {technical_standards, safety}]
  ag:faith.ISLAM ↔ ag:intl.FATF [D_Islam ∩ D_FATF = {financial regulations}]
```

**Cạnh 3 — Conflict Edge** (không hướng, labeled):

```
AG_i ~~d~~ AG_j  iff  Rule_i(d) ≠ Rule_j(d) ∧ ∄ supremacy rõ ràng

Nhãn: collision_type ∈ {normative, jurisdiction, enforcement, identity}

Ví dụ:
  ag:union.EU ~~data~~ ag:gov.US    [normative: GDPR vs CLOUD Act]
  ag:std.ISO ~~tech~~ ag:gov.CN     [normative: ISO vs GB standards]
  ag:faith.ISLAM ~~finance~~ banking_system [identity: Riba vs interest]
```

### V.3 Đặc tính topo của GPT

**Không phẳng (Non-flat):** Quyền lực có hierarchy trong từng domain, nhưng không có global flat ordering.

**Không tuyến tính:** Dominance trong domain A không imply dominance trong domain B.

**Có cycle:** AG_i ≻^data AG_j, AG_j ≻^military AG_i, AG_i ≻^trade AG_j
→ Cycle trong dominance graph → no global winner.

**Gravity well model:**

```
Thay vì hierarchy, GPT là tập các "gravity wells":

  EU = Normative Regulatory Gravity Well
       → Pulls MNCs toward GDPR compliance globally (Brussels Effect)
       → Dominant in: data, competition, digital markets

  US = Security-Military-Economic Gravity Well
       → Dominant in: national security, financial infrastructure, tech supply chain
       → OFAC sanctions reach globally via USD dominance

  CN = Domestic Regulatory + Economic Scale Well
       → Dominant in: domestic market access (1.4B consumers)
       → Increasing tech standard-setting influence (5G, BRI)

  ITU/ISO = Technical Legitimacy Well
       → Dominant in: protocol standards, interoperability
       → Without technical legitimacy → systems don't communicate

  Islam/Christianity = Moral Gravity Well
       → Dominant in: personal identity, moral conduct
       → Cannot be "enforced away" — internal conviction

MNA nằm tại giao điểm của nhiều gravity wells.
Mỗi well có attractive force = DomainScore(AG, d) × Exposure_MNA(d).
```

### V.4 GPT Stability Theorem

```
GPT ổn định iff:

CONDITION 1 — Local acyclicity:
  ∀ domain d: supremacy graph G_d is a DAG (directed acyclic graph)
  [Không có A ≻^d B ≻^d A — cycle trong single domain]

CONDITION 2 — Conflict resolvability:
  ∀ conflict edge (AG_i ~~d~~ AG_j): ∃ ARM_G resolution
  [Mọi xung đột đều có path giải quyết, dù không perfect]

CONDITION 3 — Boundary respect:
  ∀ AG_k: khai báo rõ domain boundaries
  [AG không tuyên bố jurisdiction vô hạn]

Nếu một trong ba conditions fail → GPT → Fragmentation zones
```

---

## VI. MNA Risk Exposure Calculation

```
Risk_Exposure(MNA) = Σ_k APV(AG_k) ⊙ R_exposure

  R_exposure = vector đánh trọng số theo mức độ rủi ro từng trục:
    L: 0.9  (luật thay đổi → compliance cost)
    I: 0.7  (giải thích luật → unpredictability)
    E: 1.0  (cưỡng chế → direct penalty)
    O: 0.9  (override rights → structural disruption)
    J: 0.8  (jurisdiction conflict → legal exposure)
    C: 0.85 (economic control → financial impact)
    S: 0.5  (standard → compliance cost, lower immediate risk)
    G: 0.4  (symbolic → reputational, lower legal risk)

Collision_Surface(MNA) = Σ_{i≠j} CI(AG_i, AG_j, d) × w_d × Exposure(MNA, d)

  High Collision Surface → cần GA1 level A1 wrapper
  Low Collision Surface → LA1 + basic compliance sufficient
```

**Collision Surface thresholds:**

| Score | Classification | Recommended Structure |
|-------|---------------|----------------------|
| < 5 | LOW | LA1 only, standard compliance |
| 5–15 | MEDIUM | LA1 + RA1 regional |
| 15–35 | HIGH | Full LA1/RA1/GA1 stack |
| > 35 | SYSTEMIC | GA1 + dedicated ARM_G + HI oversight |

---

## VII. APV Visualization — Spider Chart Format

```
APV(ag:union.EU):
  L: ████████████████████ 0.90
  I: ████████████████▌    0.85
  E: ████████████████     0.80
  O: ██████████████       0.70
  J: ████████████████████ 0.90
  C: ███████████████      0.75
  S: ██████████████       0.70
  G: ██████               0.30

APV(ag:std.ISO):
  L: ████                 0.20
  I: ██████               0.30
  E: ██                   0.10
  O: ░                    0.00
  J: ████                 0.20
  C: ████▌                0.23
  S: ██████████████████▌  0.95
  G: ██████████████       0.70

APV(ag:faith.ISLAM):
  L: ██████████           0.50
  I: ██████████████       0.70
  E: ███████              0.35
  O: ██████               0.30
  J: ░                    0.00
  C: ░                    0.00
  S: ████                 0.20
  G: ██████████████████▌  0.95
```

---

*CSA authored | `infra/core/ara/g/csa/11-apv-gpt.md`*
