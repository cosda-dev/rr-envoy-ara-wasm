# AID Schema — LA1 / RA1 / GA1
> **Artifact:** `infra/core/ara/g/csa/07-aid-schema.md`
> **Author:** CSA v1.0 | **Status:** CANONICAL_DRAFT

---

## I. AID — Authority Identity

**AID** là định danh chuẩn hóa của một A1 wrapper trong hệ federation.

### Yêu cầu thiết kế

```
1. Machine-parseable          — có thể parse deterministic
2. Jurisdiction-aware         — encode AG jurisdiction
3. Collision-traceable        — phát hiện overlap từ AID
4. Ownership × Liability safe — không vi phạm invariance
5. Globally unique namespace  — no AID collision
```

### Cú pháp tổng quát

```
AID := A1:<Layer>:<JurisdictionCode>:<EntityCode>:<RiskClass>:<Version>

Layer:          LA1 | RA1 | GA1
JurisdictionCode: ISO 3166-1 alpha-2 (quốc gia) | ISO 3166 region | GLOBAL
EntityCode:     Registry-specific legal entity identifier
RiskClass:      Low | Regulated | Critical | Systemic
Version:        vX (integer, increments on schema change)
```

---

## II. LA1 — Local Authority Wrapper

### AID Format

```
A1:LA1:<ISO3166-2>:<LegalEntityID>:<RegClass>:vX
```

### Ví dụ

```
A1:LA1:DE:HRB123456:Regulated:v2        → Apple GmbH Germany
A1:LA1:US:DE-789445:Systemic:v3         → Apple Inc. US (systemic = TBTF flag)
A1:LA1:VN:0101234567:Regulated:v1       → Vietnamese subsidiary
A1:LA1:IE:IE9999999:Regulated:v2        → Apple Distribution International
A1:LA1:CN:91XXXXXXXXXX:Critical:v2      → China subsidiary (Critical = high AG exposure)
```

### LA1 Attributes — Bắt buộc

| Attribute | Type | Mô tả |
|-----------|------|-------|
| `aid` | String | AID string (unique, immutable) |
| `legal_name` | String | Tên pháp lý đăng ký |
| `registered_jurisdiction` | ISO3166 | Quốc gia/bang đăng ký |
| `primary_ag` | AID_AG | AG có thẩm quyền cao nhất |
| `binding_ag_list` | [AID_AG] | Tất cả AG có tác động |
| `reg_class` | Enum | Low/Regulated/Critical/Systemic |
| `capital_buffer` | Decimal | Tỷ lệ vốn đệm tối thiểu (% of liability) |
| `enforcement_exposure` | Float | Score 0.0–10.0 |
| `liability_scope` | Enum | LOCAL_ONLY |
| `cross_liability` | Boolean | ALWAYS false |
| `residual_to` | AID_RA1 \| AID_GA1 | Escalation target |
| `created_at` | Timestamp | |
| `version` | Integer | Schema version |

### LA1 ⊆ Jurisdiction(AG_k) — Invariant

```
LA1.registered_jurisdiction ∈ AG_primary.jurisdiction.geographic
AND
LA1.binding_ag_list ⊆ {AG | LA1.jurisdiction ∈ AG.jurisdiction_scope}

Violation → AID invalid → LA1 rejected by federation registry
```

---

## III. RA1 — Regional Aggregation Wrapper

### AID Format

```
A1:RA1:<RegionCode>:<AggregationID>:<Scope>:vX

RegionCode:     EU | ASEAN | NAFTA | GCC | AU_NZ | ...
AggregationID:  MNA-internal identifier for this regional cluster
Scope:          domains covered (e.g. "Trade+Data+Competition")
```

### Ví dụ

```
A1:RA1:EU:APPLE-EU-01:Trade+Data+Competition:v2
A1:RA1:ASEAN:TOYOTA-ASEAN-01:Manufacturing+Trade:v1
A1:RA1:NAFTA:SIEMENS-NA-01:Industrial+Defense:v3
```

### RA1 Attributes — Bắt buộc

| Attribute | Type | Mô tả |
|-----------|------|-------|
| `aid` | String | AID string |
| `region_code` | String | ISO region identifier |
| `member_la1` | [AID_LA1] | Danh sách LA1 thành viên |
| `harmonized_rule_set` | RuleSetID | ID của harmonized compliance rules |
| `conflict_precedence_matrix` | ConflictMatrix | Xử lý collision intra-region |
| `regional_compliance_engine` | EngineID | Engine ID chạy harmonized rules |
| `scope_domains` | [Domain] | Domains được harmonize |
| `liability_net_new` | ALWAYS = 0 | RA1 không tạo liability mới |
| `escalation_target` | AID_GA1 | Escalate to này nếu cross-region |
| `member_quorum_threshold` | Float | % LA1 phải approve global decisions |

### RA1 = ∪ LA1_i (same region)

```
RA1_EU.coverage = ∪ {LA1_k | k ∈ EU_countries}

RA1_EU.compliance_scope:
  GDPR: applies to ALL member LA1_k
  EU_Competition: applies to ALL member LA1_k
  ...

RA1 conflict_precedence_matrix (EU example):
  [ag:gov.US(CLOUD_Act)] vs [ag:union.EU(GDPR)]:
    resolution: EU_GDPR_APPLIES_FIRST
    mechanism:  data_localization_EU_servers
    fallback:   adequacy_decision_or_SCCs

  [ag:intl.WTO(free_trade)] vs [ag:union.EU(CBAM)]:
    resolution: CBAM_VALID_UNDER_WTO_EXCEPTIONS
    mechanism:  Article_XX_GATT_exception
```

---

## IV. GA1 — Global Meta Wrapper

### AID Format

```
A1:GA1:GLOBAL:<MNA-ID>:<SystemicTier>:vX

MNA-ID:       Identifier của MNA (company name / consortium ID)
SystemicTier: Standard | Important | Systemic
              (Systemic = if fails, creates systemic risk globally)
```

### Ví dụ

```
A1:GA1:GLOBAL:MNA-APPLE:Systemic:v4
A1:GA1:GLOBAL:MNA-TOYOTA:Important:v3
A1:GA1:GLOBAL:CONSORTIUM-SWIFT:Systemic:v5
```

### GA1 Attributes — Bắt buộc

| Attribute | Type | Mô tả |
|-----------|------|-------|
| `aid` | String | AID string |
| `mna_id` | String | MNA identifier |
| `systemic_tier` | Enum | Standard/Important/Systemic |
| `jurisdiction_vector` | JurisdictionVector | Full JV — tất cả AG ảnh hưởng |
| `residual_liability_buffer` | Decimal | Capital buffer cho residual risks |
| `arbitration_protocol` | ProtocolID | Mechanism giải xung đột cross-region |
| `capital_firewall_mapping` | FirewallMap | Mapping LA1 → capital allocation |
| `sovereign_conflict_registry` | CollisionGraph | Full collision graph |
| `member_ra1` | [AID_RA1] | RA1 thành viên |
| `member_la1_direct` | [AID_LA1] | LA1 không qua RA1 |
| `ga1_NOT_in_jurisdiction` | ALWAYS_TRUE | GA1 ∉ single AG jurisdiction |

### GA1 ∉ Jurisdiction(AG_k)

```
GA1 không chịu direct AR_ENFORCE của bất kỳ AG nào
GA1 có thể bị pressure nhưng không bị governed

GA1 Arbitration Protocol ví dụ:

  Cross-region collision arrives from RA1_EU vs RA1_US:
    Step 1: GA1.classify_collision(type, domain, severity)
    Step 2: GA1.check_resolution_paths()
      Path A: Treaty-based → apply existing treaty rule
      Path B: Priority → apply OverrideMatrix
      Path C: Segmentation → domain_isolation plan
      Path D: Restructure → ownership_rebalance plan
    Step 3: IF all paths unsatisfiable → HI.sovereign.decide()
    Step 4: Execute chosen path, update CollisionGraph
    Step 5: Notify all affected LA1/RA1
```

---

## V. Jurisdiction Vector — JV Extension

```yaml
JV = {
  political:  [AID_AG, ...]     # Sovereign governments
  trade:      [AID_AG, ...]     # WTO, bilateral trade treaties
  data:       [AID_AG, ...]     # Data regulators (EU = dominant)
  telecom:    [AID_AG, ...]     # ITU + national telecoms
  technical:  [AID_AG, ...]     # ISO, IEC, IEEE
  web:        [AID_AG, ...]     # W3C
  financial:  [AID_AG, ...]     # IMF, FATF, national central banks
  military:   [AID_AG, ...]     # NATO or regional alliances
  professional:[AID_AG, ...]    # Industry bodies (IATA, WHO...)
  faith:      [AID_AG, ...]     # Religious AG if relevant
}
```

**JV Collision Detection:**

```
Collision_Set(JV) = {(AG_i, AG_j, domain_d) |
  AG_i ∈ JV.domain_d
  ∧ AG_j ∈ JV.domain_d
  ∧ Rule(AG_i, domain_d) ≠ Rule(AG_j, domain_d)
}

Exposure_Index(MNA) = Σ w(AG_k → MNA) over all k in JV
  = Collision Centrality = pressure score
```

---

## VI. Liability Ring-Fencing Encoding

Mỗi LA1 AID phải chứa liability encoding:

```yaml
liability_scope:
  cross_border:     false          # NEVER allow cross-LA1 liability
  capital_isolated: true           # Capital không di chuyển tự do
  residual_to:      A1:RA1:EU:... OR A1:GA1:GLOBAL:...
  max_liability:    <currency><amount>  # Cap theo regulatory requirement
  
Invariant:
  Liability(LA1_i) → LA1_i.residual_to
  NOT → LA1_j (other jurisdiction)
```

---

## VII. AID Global Namespace — Anti-collision

```
AID Hash = BLAKE3(full_AID_string)

Registry: distributed ledger (PLB-compatible)
  Mỗi AID registered once
  Conflicts detected at registration time
  Immutable after registration (new version = new AID)

AID Versioning:
  A1:LA1:DE:HRB123456:Regulated:v2  →  schema v2
  A1:LA1:DE:HRB123456:Regulated:v3  →  new schema, different AID hash
  
  Old version AID: deprecated, not deleted
  All MLB events reference full AID including version
```

---

## VIII. Stability Matrix — A1 Architecture

| Tầng | Quan hệ với AG | Liability | Collision role |
|------|---------------|-----------|----------------|
| OE | Directly governed | Bare legal | Exposed |
| LA1 | Complies with AG_k | LOCAL_ONLY ring-fenced | Absorbs local |
| RA1 | Harmonizes within region | Zero net-new | Resolves intra-region |
| GA1 | Not governed by any single AG | Residual buffer | Resolves cross-region |

```
GA1.capital_buffer ≥ Σ ResidualRisk(RA1_r) + Σ ResidualRisk(LA1_direct)

IF this condition breaks → MNA requires restructuring
```

---

*CSA authored | infra/core/ara/g/csa/07-aid-schema.md*
