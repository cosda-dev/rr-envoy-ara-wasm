# Multi-Actor AG Alliance — Liên minh Chính quyền
> **Artifact:** `infra/core/ara/g/csa/03-multi-ag-alliance.md`
> **Author:** CSA v1.0 | **Status:** CANONICAL_DRAFT

---

## I. Tổng quan

**Multi-Actor AG Alliance** là khi nhiều AG hợp thành một **liên minh** — chia sẻ một số quyền AR_ENFORCE / AR_OVER_RIGHT trong một domain cụ thể, trong khi vẫn giữ chủ quyền riêng.

```
Alliance(AG_1, AG_2, ..., AG_n) = {
  shared_domain: D,
  shared_enforcement: AR_ENFORCE|D,
  individual_sovereignty: preserved,
  collision_resolution: treaty_based
}
```

**Nguyên tắc cốt lõi:** Alliance không hủy bỏ chủ quyền của thành viên — Alliance chỉ tạo ra **một lớp shared authority** trong domain được ủy quyền.

---

## II. Phân loại Alliance theo bản chất

### II.1 Political Alliance — Liên minh Chính quyền

**Đặc trưng:**
- Member states ủy quyền một phần chủ quyền cho liên minh
- Có hệ thống pháp luật chung hoặc hài hòa hóa
- AR_ENFORCE được thực thi qua cơ chế tập thể

```
EU = Political Alliance {
  members: 27 sovereign states,
  delegated_domains: [trade, competition, data_protection, environment],
  retained_sovereignty: [defense, taxation (partially), foreign_policy (partially)],
  enforcement_body: European Commission + European Court of Justice,
  override_tier: member_state < EU_law < ECJ_ruling
}
```

**Cơ chế authority trong EU:**

| Tầng | Thẩm quyền | Ví dụ |
|------|-----------|-------|
| EU Regulation | Directly applicable, overrides national law | GDPR, DMA |
| EU Directive | Must be transposed to national law | AI Act (Directive form) |
| Member state law | Fills gaps, non-conflicting areas | Tax law |

### II.2 Military Alliance — Liên minh Quân sự

**Đặc trưng:**
- AR_ENFORCE = coercive force được share
- Kích hoạt theo điều kiện cụ thể (Article 5, defense trigger)
- Trong thời bình: advisory + capability pooling
- Trong chiến tranh: AR_OVER_RIGHT tạm thời vượt quốc gia thành viên

```
NATO = Military Alliance {
  members: 32 nations,
  trigger: Article_5 (attack on one = attack on all),
  enforcement_pre_trigger: soft (exercises, standards, interoperability),
  enforcement_post_trigger: hard (military force),
  decision_mechanism: consensus (no individual veto override),
  sovereignty_note: member states RETAIN final military deployment decision
}
```

**Phân biệt NATO vs EU về AR_OVER_RIGHT:**

| Dimension | EU | NATO |
|-----------|----|----|
| Thời bình | AR_OVER_RIGHT cao (regulation) | AR_OVER_RIGHT thấp |
| Chiến tranh / Emergency | Limited | AR_OVER_RIGHT cao (collective defense) |
| Economic domain | Dominant | Không có |
| Military domain | Limited | Dominant |

### II.3 Standards Alliance — Liên minh Tiêu chuẩn

**Đặc trưng:**
- Quyền lực qua technical dependency
- AR_ENFORCE = market exclusion / certification denial
- Members thường là national standards bodies hoặc industry orgs

```
ISO/IEC JTC 1 = Standards Alliance {
  ISO + IEC joint committee,
  domain: information_technology,
  enforcement: certification_based,
  adoption_model: voluntary_but_market_required
}

ISO_IEC_W3C_coordination: {
  overlapping_domains: [web_technologies, security, encoding],
  resolution: joint_working_groups,
  supremacy: case_by_case
}
```

**Standards dependency chain:**

```
Market access
  → requires certification
  → certification requires standard compliance
  → standard set by Standards AG
  → Standards AG has de-facto AR_ENFORCE via market

AR_ENFORCE(ISO) ≠ legal_penalty
AR_ENFORCE(ISO) = market_exclusion_if_non_compliant
                + reputation_damage
                + procurement_barrier
```

### II.4 Trade Alliance — Liên minh Thương mại

```
WTO = Trade Alliance {
  members: 164 nations,
  domain: [goods_trade, services_trade, IP, dispute_resolution],
  enforcement: {
    dispute_settlement_body: DSB,
    authorized_retaliation: if_ruling_not_implemented,
    max_enforcement: economic_countermeasures
  },
  ar_over_right: {
    scope: trade_policy,
    mechanism: WTO_agreements_override_bilateral_deals (MFN principle)
  }
}
```

### II.5 Cultural / Faith Alliance

**Đặc trưng đặc biệt:** Không có centralized governance body cho hầu hết tôn giáo lớn. Authority được phân tán qua:
- Giáo hội / trung tâm học thuật (Al-Azhar, Vatican)
- Cộng đồng giáo sĩ
- Cộng đồng cơ sở

```
Islam Alliance {
  structure: decentralized,
  authority_centers: [Al-Azhar (Sunni), Khamenei_office (Shia)],
  enforcement: social_pressure + religious_ruling (fatwa),
  ar_over_right: personal_moral_domain,
  collision_with_state: frequent (Sharia vs civil law),
  resolution_mechanism: varies_by_country
}

Vatican (Catholic Church) {
  structure: hierarchical,
  head: Pope,
  enforcement: excommunication + canon_law,
  ar_over_right: personal_moral_domain + Catholic_institutional_domain,
  concordat_treaties: legal_agreements_with_nation_states
}
```

---

## III. Alliance Collision Patterns

Khi các Alliance va chạm:

### Pattern A: Domain Overlap

```
EU (data_domain) ↔ US (data_domain)
  Rule_EU: GDPR — data must stay in EU or adequacy-decision country
  Rule_US: CLOUD Act — US government can compel US companies for data anywhere

→ Collision Type: Normative + Jurisdiction
→ Resolution attempt: EU-US Data Privacy Framework (2023)
→ Status: contested — still subject to legal challenge
```

### Pattern B: Enforcement Conflict

```
WTO (free_trade) ↔ US/CN (national_security_sanctions)
  WTO rule: non-discrimination, most-favored-nation
  OFAC/US rule: ban trade with sanctioned entities
  CN rule: Anti-Foreign Sanctions Law — counter-sanction

→ Collision Type: Enforcement
→ Resolution: WTO dispute panel (slow), bilateral negotiation (political)
→ Pattern: WTO rulings often ignored when national security invoked
```

### Pattern C: Standards vs Sovereignty

```
ISO/IEC (technical_standards) ↔ CN (GB standards)
  ISO standard: international baseline
  CN GB standard: sometimes diverges intentionally

→ Collision Type: Normative
→ Resolution: dual compliance stack (products meet BOTH)
→ Cost: significant for MNC operating in CN
```

### Pattern D: Faith vs State Law

```
Sharia (Islamic_finance) ↔ Western financial system
  Sharia rule: no interest (Riba prohibition)
  Banking_AG: interest-based lending standard

→ Collision Type: Identity + Normative
→ Resolution: Islamic Finance instruments (Sukuk, Murabaha)
→ Note: Resolution creates PARALLEL system, not override
```

---

## IV. Alliance Governance Tiers

```
TIER 1 — Supranational (EU)
  Highest integration. Member states partially surrendered sovereignty.
  Alliance law > national law in delegated domains.

TIER 2 — Intergovernmental (NATO, WTO)
  Coordination-based. Member states retain sovereignty.
  Alliance decisions require member state implementation.

TIER 3 — Technical Body (ISO, IEC, ITU, W3C)
  Standard-setting only. No direct enforcement.
  Influence through adoption dependency.

TIER 4 — Normative Community (Faith, Cultural)
  No legal enforcement. Purely normative.
  Strong individual-level override.

                    Enforcement Power
        HIGH                              LOW
TIER1: EU ──────── TIER2: NATO/WTO ── TIER3: ISO ── TIER4: Faith
        │                  │                │              │
   Legal force        Treaty-based    Market power   Normative
   Supranational      Intergovernmental Technical     Social
```

---

## V. Alliance Stability Conditions

Một Alliance ổn định khi:

```
Stability(Alliance) iff:

  CONDITION 1 — Shared domain clarity:
    ∀ member_i, member_j:
      delegated_domain(member_i) ∩ retained_sovereignty(member_i) = ∅
      (không có vùng mơ hồ)

  CONDITION 2 — Dispute resolution exists:
    ∃ resolution_mechanism: AG_i ↔ AG_j → Unique_rule

  CONDITION 3 — Exit mechanism defined:
    ∃ exit_process: member → Alliance - {member}
    (không có exit hoặc exit too costly → instability)

  CONDITION 4 — Power balance acceptable:
    ∀ member: perceived_benefit ≥ sovereignty_cost
    (nếu cost > benefit → member leaves or defects)
```

**Ví dụ Brexit phân tích:**
```
UK (member = EU) evaluated:
  perceived_benefit: single_market + regulatory_access
  sovereignty_cost: GDPR + ECJ jurisdiction + free_movement
  
  perceived_benefit < sovereignty_cost (theo UK assessment)
  → CONDITION 4 failed
  → EXIT initiated (Brexit 2020)
```

---

*CSA authored | infra/core/ara/g/csa/03-multi-ag-alliance.md*
