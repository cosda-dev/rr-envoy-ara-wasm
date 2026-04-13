# ARM_G — Authority Resolution Mechanism · Governance Module
> **Artifact:** `infra/core/ara/g/csa/13-arm-g.md`
> **Author:** CSA v1.0 | **Status:** CANONICAL_DRAFT
> **Phụ thuộc:** `09-ars-crd.md`, `11-apv-gpt.md`, `12-apv-schema.yaml`

---

## I. Mục tiêu và Định nghĩa

**ARM_G** là hàm quyết định quyền thẩm quyền áp dụng trong ngữ cảnh collision đa AG.

```
ARM_G: (AG_i, AG_j, Actor_X, domain_d, Context) → Applicable_Authority

Đầu vào:
  AG_i, AG_j: Hai AG đang collision
  Actor_X:    MNA / LA1 / UFP particle đang bị tác động
  domain_d:   Domain xảy ra collision
  Context:    Ngữ cảnh kỹ thuật (event type, urgency, treaty status...)

Đầu ra:
  Applicable_Authority: AG_k.rule | combined_rule | ESCALATE | EXIT
```

**ARM_G không phải siêu chính phủ.** ARM_G chỉ:
- Chọn rule áp dụng theo ngữ cảnh hiện tại
- Không override AG sovereignty
- Không tạo ra rule mới
- Chỉ routing quyết định đến đúng authority

---

## II. Kiến trúc 5 Tầng

```
┌─────────────────────────────────────────────────────────────┐
│  INPUT: Collision Event                                     │
│  (AG_i ↔ AG_j, Actor_X, domain_d, Context)                 │
└────────────────────┬────────────────────────────────────────┘
                     │
                     ↓
┌─────────────────────────────────────────────────────────────┐
│  LAYER 1 — JURISDICTION FILTER                             │
│  Loại AG không có jurisdiction trên Actor_X                │
└────────────────────┬────────────────────────────────────────┘
                     │ (filtered collision set)
                     ↓
┌─────────────────────────────────────────────────────────────┐
│  LAYER 2 — DOMAIN PRIORITY MAP                             │
│  Áp dụng OverrideMatrix[domain_d]                          │
│  Nếu có supremacy rõ ràng → RESOLVE                        │
└────────────────────┬────────────────────────────────────────┘
                     │ (nếu tie hoặc no clear order)
                     ↓
┌─────────────────────────────────────────────────────────────┐
│  LAYER 3 — APV WEIGHTED COMPARISON                         │
│  Tính DomainScore(AG_i, d) vs DomainScore(AG_j, d)         │
│  Nếu score gap > threshold → RESOLVE                       │
└────────────────────┬────────────────────────────────────────┘
                     │ (nếu scores too close)
                     ↓
┌─────────────────────────────────────────────────────────────┐
│  LAYER 4 — TREATY / ALLIANCE OVERRIDE                      │
│  Kiểm tra Treaty(AG_i, AG_j) và Alliance bindings          │
│  Nếu treaty exists → apply treaty rule → RESOLVE          │
└────────────────────┬────────────────────────────────────────┘
                     │ (nếu không có treaty hoặc treaty fails)
                     ↓
┌─────────────────────────────────────────────────────────────┐
│  LAYER 5 — RESIDUAL ARBITRATION                            │
│  GA1 arbitration → International court → EXIT              │
└─────────────────────────────────────────────────────────────┘
```

---

## III. Layer 1 — Jurisdiction Filter

**Mục tiêu:** Thu hẹp collision set về chỉ AG có jurisdiction thực sự.

```
Filter(AG_set, Actor_X, domain_d):

  FOR each AG_k in AG_set:
    KEEP if:
      Actor_X ∈ Jurisdiction(AG_k)        // territorial/nationality
      OR AG_k.AR_EXTRATERRITORIAL > 0.5   // extraterritorial reach applicable
         AND Actor_X.operations affect AG_k.territory

    REMOVE if:
      Actor_X ∉ Jurisdiction(AG_k)
      AND AG_k.AR_EXTRATERRITORIAL = 0
      AND no treaty binds Actor_X to AG_k

  RETURN: filtered_ag_set

```

**Ví dụ — Cloud MNC với EU data:**

```
Collision set ban đầu: [ag:union.EU, ag:gov.US, ag:std.ITU, ag:faith.ISLAM]
Actor_X: Cloud MNC (US company, EU servers, global users)
Domain_d: data_privacy

Filter:
  ag:union.EU   → KEEP  (EU user data → GDPR extraterritorial)
  ag:gov.US     → KEEP  (US company → CLOUD Act applies)
  ag:std.ITU    → KEEP  (network protocol compliance)
  ag:faith.ISLAM→ REMOVE (data privacy ≠ faith domain for corporate actor)

Filtered set: [ag:union.EU, ag:gov.US, ag:std.ITU]
```

---

## IV. Layer 2 — Domain Priority Map

**Mục tiêu:** Áp dụng supremacy order đã được định nghĩa trước cho từng domain.

```
DomainPriorityMap = {
  domain: ordered_list_of_AG_supremacy
}
```

**Canonical Override Matrix v1.0:**

| Domain | Supremacy (1st) | Supremacy (2nd) | Advisory |
|--------|----------------|----------------|---------|
| `military_defense` | NATO (in conflict) / National Gov (peacetime) | Coalition partner | CSTO |
| `data_privacy` | Highest-standard AG (EU GDPR globally) | National data law | ISO 27001 |
| `trade` | Bilateral treaty > WTO (MFN baseline) | Regional trade bloc | National tariff |
| `financial` | National central bank | IMF (conditionality) | FATF |
| `telecom` | ITU (spectrum) | National telecom regulator | Industry standard |
| `technical_std` | Mandatory national standard (if exists) | ISO/IEC/IEEE | Industry consortium |
| `web` | W3C baseline + National regulations | Industry de-facto | Browser consensus |
| `ai_digital` | EU AI Act (strictest, Brussels Effect) | National AI regulation | ISO/IEC 42001 |
| `culture_faith` | Individual constitutional rights | National secular law | Religious community norms |

**Priority Map logic:**

```
PRIORITY_MAP_RESOLVE(AG_i, AG_j, domain_d):

  priority_list = DomainPriorityMap[domain_d]

  rank_i = priority_list.indexOf(AG_i)   // -1 if not in list
  rank_j = priority_list.indexOf(AG_j)

  IF rank_i < rank_j:    // lower rank = higher priority
    RETURN AG_i.rule
  ELIF rank_i > rank_j:
    RETURN AG_j.rule
  ELIF rank_i == rank_j:
    RETURN PROCEED_TO_LAYER_3   // tie → APV comparison
  ELSE:   // one or both not in priority list
    RETURN PROCEED_TO_LAYER_3
```

---

## V. Layer 3 — APV Weighted Comparison

**Mục tiêu:** Nếu Domain Priority Map không có kết quả rõ ràng, dùng APV để tính score.

```
Score(AG_k, domain_d) = DomainScore(AG_k, d)
  = Σ_i APV_k(i) × R_d(i)    (dot product)
  → Normalize to [0, 1]

RESOLUTION:
  IF |Score(AG_i, d) - Score(AG_j, d)| > threshold (= 0.05):
    RETURN argmax(Score(AG_i, d), Score(AG_j, d)).rule

  IF delta ≤ threshold:
    RETURN PROCEED_TO_LAYER_4   // Too close → need treaty check
```

**APV Comparison — EU vs US, data_privacy:**

```
APV(EU, data_privacy) = APV(EU) ⊙ R[data_privacy]
  = (0.9×0.8, 0.85×0.7, 0.8×0.6, 0.7×0.7, 0.9×0.9, 0.75×0.3, 0.7×0.2, 0.3×0.1)
  = (0.72, 0.595, 0.48, 0.49, 0.81, 0.225, 0.14, 0.03)
  Score_EU = 0.436

APV(US, data_privacy) = (0.8, 0.63, 0.57, 0.665, 0.855, 0.285, 0.08, 0.03)
  Score_US = 0.489

Delta = |0.436 - 0.489| = 0.053 ≈ threshold (0.05)

→ Borderline. Không có clear winner. 
→ PROCEED TO LAYER 4 (treaty check)

Interpretation:
  US has nominally higher APV score, but EU has "Brussels Effect" multiplier
  in data domain. No clear supremacy. This is exactly where EU-US DPF
  (Data Privacy Framework) became necessary.
```

---

## VI. Layer 4 — Treaty / Alliance Override

**Mục tiêu:** Kiểm tra các thỏa thuận đã ký kết giữa hai AG.

```
TREATY_RESOLVE(AG_i, AG_j, domain_d):

  treaties = TreatyDatabase.lookup(AG_i, AG_j, domain_d)

  FOR each treaty in treaties:
    IF treaty.status == ACTIVE:
      IF treaty.domain == domain_d OR domain_d ∈ treaty.scope:
        RETURN treaty.applicable_rule

  alliance_rules = AllianceDatabase.lookup(AG_i, AG_j)
  IF alliance_rules.applicable_to(domain_d):
    RETURN alliance_rules.rule

  RETURN PROCEED_TO_LAYER_5
```

**Treaty Database (partial):**

```yaml
treaties:

  EU_US_DPF:
    parties: [ag:union.EU, ag:gov.US]
    domain: data_privacy
    status: ACTIVE  # 2023 — subject to ongoing legal challenge
    rule: "US entities self-certify EU data protection adequacy"
    notes: "Contested — Schrems III challenge pending"
    fallback: SCCs (Standard Contractual Clauses)

  WTO_GATT:
    parties: [ag:intl.WTO, all_members]
    domain: trade
    status: ACTIVE
    rule: "MFN (Most-Favored Nation) + GATT exceptions Article XX"

  TRIPS:
    parties: [ag:intl.WTO, all_members]
    domain: intellectual_property
    status: ACTIVE
    rule: "Minimum IP protection standards"

  NATO_Article5:
    parties: [ag:alliance.NATO, all_member_states]
    domain: military_defense
    status: ACTIVE
    rule: "Collective defense — attack on one = attack on all"
    trigger: "Article 5 invocation required"

  ITU_Radio_Regulations:
    parties: [ag:std.ITU, all_member_states]
    domain: spectrum_telecom
    status: ACTIVE
    rule: "Spectrum allocation binding international treaty"
    notes: "Rare example of Standards AG with treaty-level enforcement"
```

---

## VII. Layer 5 — Residual Arbitration

**Mục tiêu:** Xử lý các collision không thể giải quyết ở 4 tầng trên.

```
RESIDUAL_ARBITRATION(AG_i, AG_j, Actor_X, domain_d):

  Step 1 — GA1 Evaluate Options:
    options = [
      A: Compliance_Segmentation,
      B: Domain_Isolation,
      C: Temporal_Staggering,
      D: Entity_Restructure,
      E: Market_Exit
    ]

    FOR each option:
      score = feasibility × compliance_cost × time_to_implement
    
    best_option = argmax(score)

  Step 2 — HI Sovereign Decision:
    IF best_option.risk_class == CRITICAL:
      ESCALATE to hi.sovereign → HI decides
    ELSE:
      ga1.implement(best_option)

  Step 3 — Execute and Log:
    mlb.log(collision_resolution_event)
    notify(all_affected_la1, ra1)
    update(sovereign_conflict_registry)

  IF all options UNSATISFIABLE:
    RETURN EXIT_JURISDICTION(domain_d)
    // Market exit from collision zone
```

**Residual Options Detail:**

| Option | Mô tả | Khi nào dùng | Cost |
|--------|-------|-------------|------|
| A. Compliance Seg | Chạy song song hai compliance stacks | Domains separable | Cao (2× ops) |
| B. Domain Isolation | Tách thực thể theo domain | Data/ops có thể tách | Trung bình |
| C. Temporal Stagger | Rule A áp dụng phase 1, Rule B phase 2 | Conflicting timelines | Thấp |
| D. Entity Restructure | Tạo entity mới cho conflicting domain | Structural conflict | Rất cao |
| E. Market Exit | Rút khỏi jurisdiction | Cost > benefit | - |

---

## VIII. Formal ARM_G Function

```
ARM_G(AG_i, AG_j, Actor_X, domain_d, Context) =

  Argmax_{AG_k ∈ FilteredSet(Actor_X, domain_d)} (
    JurisdictionWeight(AG_k, Actor_X)    × 0.20 +
    DomainPriority(AG_k, domain_d)       × 0.30 +
    APVScore(AG_k, domain_d)             × 0.25 +
    TreatyModifier(AG_i, AG_j, domain_d) × 0.25
  )

Trọng số:
  DomainPriority: 0.30  (explicit supremacy quan trọng nhất)
  TreatyModifier: 0.25  (treaty > raw power score)
  APVScore:       0.25  (power tiebreaker)
  JurisWeight:    0.20  (scope filter)

IF score_max - score_second ≤ 0.05:
  PROCEED to Residual Arbitration (Layer 5)
```

---

## IX. ARM_G Deployment Architecture

```
                 GLOBAL ARM_G
                 (GA1 level)
                    │
        ┌───────────┼───────────┐
        ↓           ↓           ↓
   REGIONAL       REGIONAL    REGIONAL
   ARM_G(EU)    ARM_G(ASEAN)  ARM_G(US)
   (RA1 level)               
        │
   ┌────┴────┐
   ↓         ↓
LOCAL      LOCAL
ARM_G(DE) ARM_G(FR)
(LA1 level)

Routing:
  Collision within single jurisdiction → LOCAL ARM_G
  Collision within region → REGIONAL ARM_G
  Collision cross-region → GLOBAL ARM_G
  Unsatisfiable globally → HI Sovereign decision
```

**ARM_G Integration vào A1 Wrapper:**

```yaml
# LA1 integration
la1.arm_g:
  local_arm_g_id: "arm_g:local:DE:v2"
  domain_priority_map: "domain_matrix:EU:v3"
  treaty_database_ref: "treaties:EU_bilateral:v5"
  apv_registry_ref: "apv:canonical:v1.0"
  escalation_to: "arm_g:regional:EU:v2"

# RA1 integration
ra1.arm_g:
  regional_arm_g_id: "arm_g:regional:EU:v2"
  override_matrix: "override:EU:v3"
  treaty_scope: "EU_multilateral + EU_bilateral"
  escalation_to: "arm_g:global:MNA-APPLE:v4"

# GA1 integration
ga1.arm_g:
  global_arm_g_id: "arm_g:global:MNA-APPLE:v4"
  sovereign_conflict_registry: ref(collision_graph)
  hi_escalation_trigger: "collision_intensity > 0.4 AND options.all = UNSATISFIABLE"
  residual_options: [compliance_seg, domain_isolation, entity_restructure, exit]
```

---

## X. Case Study — EU vs US vs ITU (Cloud MNC)

**Tình huống:** US DOJ yêu cầu Cloud MNC cung cấp dữ liệu EU citizen. GDPR cấm.

```
ARM_G(ag:gov.US, ag:union.EU, CloudMNC, data_privacy, {event: US_subpoena}):

LAYER 1 — Jurisdiction Filter:
  ag:gov.US: KEEP (CloudMNC = US company)
  ag:union.EU: KEEP (Data of EU citizens)
  ag:std.ITU: KEEP (network infra compliance)
  Filtered: [US, EU, ITU]

LAYER 2 — Domain Priority Map:
  data_privacy supremacy: "Highest-standard AG"
  EU GDPR = strictest data law globally
  US = "national security exception"
  
  Priority Map has no clear resolution:
    EU: civilian data protection
    US: national security override
  → PROCEED TO LAYER 3

LAYER 3 — APV Score:
  Score(EU, data) = 0.436
  Score(US, data) = 0.489
  Delta = 0.053 ≈ threshold
  → Borderline. PROCEED TO LAYER 4

LAYER 4 — Treaty:
  EU_US_DPF: ACTIVE but contested
    Rule: "SCCs + adequacy decision framework"
    But CLOUD Act subpoena potentially overrides DPF
  → Treaty provides partial resolution but not clear winner
  → PROCEED TO LAYER 5 (Residual)

LAYER 5 — Residual Arbitration:
  GA1 evaluates:
    Option A: Dual stack (EU data on EU servers, US data on US servers)
    Option B: Geo-fencing + encryption (data minimization approach)
    Option C: Legal challenge (contest subpoena in US courts first)
    Option D: Entity restructure (EU entity handles EU data independently)

  Best option: Option A + B combined (structural)
    EU servers: GDPR-compliant LA1_EU handles
    US servers: CLOUD Act-compliant LA1_US handles
    Cross-border: only via legal gateway + SCCs
    Encryption: end-to-end so US entity cannot technically produce EU data

  ARM_G output: STRUCTURAL_SPLIT + ENCRYPTION_BARRIER
  
  ITU role: Advisory only — ensure network protocol compliance
             during architectural split (Layer 5 finding)
```

**Kết quả:** Option C (Structural Split / Geo-Fencing) — như trong document phân tích case.

---

## XI. ARM_G Stability Theorem (Formal)

```
ARM_G is STABLE iff:

CONDITION 1 — Completeness:
  ∀ collision (AG_i, AG_j, Actor_X, d):
    ARM_G(...) ≠ UNDEFINED

CONDITION 2 — Consistency:
  Same inputs → same output (deterministic)
  ARM_G is a function, not nondeterministic

CONDITION 3 — Non-cyclicity:
  ARM_G(AG_i, AG_j, X, d) = AG_i
  does NOT imply ARM_G(AG_j, AG_i, X, d) = AG_j
  (asymmetric resolution — no contradiction)

CONDITION 4 — Tractability:
  ARM_G terminates in bounded time (5 layers maximum)
  No infinite loop → Layer 5 always terminates via GA1 decision

Fragmentation condition:
  IF Condition 1 fails (UNDEFINED output) AND
     Actor_X has no viable exit option:
  → Structural Fragmentation of MNA
```

---

## XII. ARM_G Interface Spec (cho ARE integration)

```python
class ARMG:
    def __init__(self, domain_priority_map, treaty_db, apv_registry):
        self.domain_map = domain_priority_map
        self.treaties = treaty_db
        self.apv = apv_registry

    def resolve(self, ag_i: AID_AG, ag_j: AID_AG,
                actor_x: ActorRef, domain: Domain,
                context: Context) -> Resolution:

        # Layer 1
        filtered = self.jurisdiction_filter([ag_i, ag_j], actor_x, domain)
        if len(filtered) <= 1:
            return Resolution(authority=filtered[0] if filtered else None,
                            method="JURISDICTION_FILTER")

        # Layer 2
        result = self.domain_priority_map.resolve(filtered, domain)
        if result.confidence > 0.7:
            return Resolution(authority=result.winner, method="DOMAIN_PRIORITY")

        # Layer 3
        scores = {ag: self.apv.domain_score(ag, domain) for ag in filtered}
        max_ag = max(scores, key=scores.get)
        if max(scores.values()) - sorted(scores.values())[-2] > 0.05:
            return Resolution(authority=max_ag, method="APV_SCORE")

        # Layer 4
        treaty = self.treaties.lookup(ag_i, ag_j, domain)
        if treaty and treaty.status == "ACTIVE":
            return Resolution(authority=treaty.rule, method="TREATY")

        # Layer 5
        options = self.evaluate_residual_options(actor_x, domain, context)
        if options:
            return Resolution(
                authority=None,
                structural_option=options.best,
                method="RESIDUAL_ARBITRATION"
            )

        return Resolution(
            authority=None,
            method="HI_ESCALATION",
            requires_hi_decision=True
        )
```

---

*CSA authored | `infra/core/ara/g/csa/13-arm-g.md`*
