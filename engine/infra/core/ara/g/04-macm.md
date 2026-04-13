# MACM — Multi-AG Collision Model
> **Artifact:** `infra/core/ara/g/csa/04-macm.md`
> **Author:** CSA v1.0 | **Status:** CANONICAL_DRAFT

---

## I. Định nghĩa vấn đề

**Multi-AG Collision** xảy ra khi:

1. Một Actor X thuộc nhiều miền thẩm quyền: `X ∈ ∩ Domain(AG_i)`
2. Các AG đó có rule mâu thuẫn: `Rule_i ≠ Rule_j`
3. Cả hai AG đều có AR_ENFORCE trên X trong domain đó

```
AG_i ─── AR_ENFORCE ──→ X
AG_j ─── AR_ENFORCE ──→ X
AG_i.Rule_i ↔ AG_j.Rule_j = CONFLICT

→ X bị kéo hai chiều → Structural pressure
```

**Không tồn tại Global Total Order** — không có AG nào có jurisdiction toàn cầu tuyệt đối, do đó collision là **tất yếu** trong môi trường đa chủ quyền.

---

## II. Collision Space (Không gian Va chạm)

### Định nghĩa formal

```
Collision Space = {(AG_i, AG_j, Domain_d, Actor_X) |
    AG_i.domain ∩ AG_j.domain ∩ Domain_d ≠ ∅
    ∧ Rule_i(Domain_d) ≠ Rule_j(Domain_d)
    ∧ X ∈ Jurisdiction(AG_i) ∩ Jurisdiction(AG_j)
}
```

### Ví dụ Collision Space thực tế

```
Apple Inc. (Actor X) trong Collision Space:

  AG_i = ag:union.EU  (GDPR, DMA, DSA)
  AG_j = ag:gov.US    (CLOUD Act, FISA)
  Domain_d = data_privacy

  Rule_EU: user data must not leave EU without adequacy decision
  Rule_US: US DOJ can compel Apple to provide any data on US servers
  
  Conflict: Apple cannot simultaneously:
    (a) Keep EU user data in EU per GDPR
    (b) Provide EU user data to US DOJ per CLOUD Act subpoena
    
  X bị kéo bởi cả hai AG trong cùng domain.
```

---

## III. Bốn Loại Collision

### Collision Type 1 — Normative Collision

**Định nghĩa:** Chuẩn mực xung đột — cùng một hành vi được AG_i yêu cầu nhưng AG_j cấm, hoặc ngược lại.

```
AG_i: REQUIRE(action_A)
AG_j: PROHIBIT(action_A)
```

**Ví dụ thực tế:**

| AG_i | AG_j | Domain | Conflict |
|------|------|--------|---------|
| EU (GDPR) | US (CLOUD Act) | Data | Giữ data local vs xuất dữ liệu |
| ISO (standard X) | CN (GB standard Y) | Technical | Hai chuẩn kỹ thuật không tương thích |
| Vatican (marriage law) | France (civil law) | Marriage | Hôn nhân công giáo vs dân sự |

### Collision Type 2 — Jurisdiction Collision

**Định nghĩa:** Hai AG đều tuyên bố có quyền tài phán trên cùng Actor X hoặc cùng sự kiện.

```
AG_i: X ∈ Jurisdiction(AG_i)  [claim 1]
AG_j: X ∈ Jurisdiction(AG_j)  [claim 2]
AG_i.rule ≠ AG_j.rule
```

**Ví dụ:**

| Scenario | AG_i | AG_j | Conflict |
|----------|------|------|---------|
| US company hoạt động tại VN | ag:gov.US | ag:gov.VN | Luật nào áp dụng cho giao dịch? |
| EU citizen dùng dịch vụ US | ag:union.EU | ag:gov.US | GDPR vs FISA |
| Công dân CN ở nước ngoài | ag:gov.CN | ag:gov.host | Luật CN vs luật nước sở tại |

### Collision Type 3 — Enforcement Collision

**Định nghĩa:** Một AG yêu cầu Actor X thực hiện hành động H, AG khác cấm hoặc ngăn H.

```
AG_i: MANDATE(X, action_H)
AG_j: PROHIBIT(X, action_H)
→ X không thể thỏa mãn cả hai
```

**Ví dụ:**

| AG_i | AG_j | Enforcement Conflict |
|------|------|---------------------|
| WTO (free trade) | US/CN (sanctions) | WTO: no discrimination; Sanctions: ban trade with listed entities |
| EU (GDPR erasure right) | US (litigation hold) | GDPR: delete user data on request; US court: preserve all evidence |
| ISO (open standard) | Corporate patent AG | ISO RF policy vs standard essential patent enforcement |

### Collision Type 4 — Identity Collision

**Định nghĩa:** Actor X có ràng buộc identity/cultural từ AG khác mâu thuẫn với nghĩa vụ pháp lý của jurisdiction.

```
Actor X: Muslim employee at Western bank
AG_faith.ISLAM: PROHIBIT(riba = interest-based activities)
AG_gov.UK: no restriction on interest (legal)
→ X bị mâu thuẫn giữa tín ngưỡng và nghề nghiệp
```

**Đây là loại collision khó giải quyết nhất** vì nó liên quan đến identity của cá nhân, không chỉ pháp lý.

**Ví dụ:**

| Faith AG | State AG | Identity Conflict |
|----------|----------|-------------------|
| ISLAM | financial_system | Riba prohibition |
| CHRIST (Catholic) | civil_law | Abortion, contraception |
| HINDU | caste-aware_policy | Caste system vs equality law |
| JUDAH | dietary_law | Kosher requirements vs standard food regs |

---

## IV. Collision Algebra

### Partial Order Relation

Trong domain `d`, ta định nghĩa:

```
AG_i ≻_d AG_j  iff  AG_i có supremacy trong domain d

Ví dụ:
  ag:union.EU ≻_data  ag:gov.VN    (GDPR có ảnh hưởng lớn hơn luật data VN)
  ag:gov.VN  ≻_local  ag:union.EU  (luật VN sovereign trong lãnh thổ VN)
  ag:alliance.NATO ≻_defense ag:union.EU
  ag:std.ISO ≻_technical_std ag:gov.VN  (ISO 9001 > tiêu chuẩn địa phương)
```

**Không tồn tại thứ tự toàn phần (No Total Order):**

```
∄ AG_supreme: ∀ AG_k, AG_supreme ≻_d AG_k for all d

Proof sketch:
  ag:union.EU ≻_data ag:gov.US?  → No, US CLOUD Act conflicts
  ag:gov.US ≻_military ag:union.EU?  → Partially (NATO context)
  ag:std.ISO ≻_technical ag:gov.CN?  → No, CN has mandatory GB standards
  
  → No single AG dominates all domains globally
  → Collision Zones are unavoidable
```

### Collision Zone Definition

```
Collision Zone(AG_i, AG_j) = {d | AG_i.rule_d ≠ AG_j.rule_d
                                  ∧ ∃ Actor X in both jurisdictions}

Size of Collision Zone = number of conflicting domains
Intensity = max(AR_ENFORCE_i, AR_ENFORCE_j) × Exposure(X)
```

---

## V. Multi-AG Stability Condition

**Federation ổn định** khi tồn tại Resolution Function R:

```
R: (AG_i, AG_j, Actor_X) → Unique_Applicable_Rule

Stability Condition:
  ∀ collision (AG_i, AG_j, X):
    R(AG_i, AG_j, X) ≠ UNDEFINED

Nếu R(AG_i, AG_j, X) = UNDEFINED → fragmentation
```

### Ba Mô hình Resolution

**Model 1 — Hierarchical Sovereignty**

```
Priority(AG) = f(military_power, economic_power, legal_reach)

Stack:
  Sovereign Gov AG  > 
  Military AG >
  Trade/Finance AG >
  Standards AG >
  Professional AG >
  Cultural AG

Áp dụng: R(AG_i, AG_j, X) = rule của AG ở tier cao hơn

VÍ DỤ:
  R(ag:gov.VN, ag:std.ISO, X) = ag:gov.VN.rule
  (Luật quốc gia > tiêu chuẩn ISO trong lãnh thổ VN)

TRADE-OFF: Ổn định cao, nhưng linh hoạt thấp.
  Trong thực tế: không AG nào chấp nhận mình là "tier thấp hơn"
```

**Model 2 — Domain Segmentation**

```
Chia Actor X hoạt động thành từng domain riêng biệt:
  X_data  → ag:union.EU.rule
  X_trade → ag:intl.WTO.rule
  X_defense → ag:alliance.NATO.rule

R(AG_i, AG_j, X) = route(X) to correct X_domain

TRADE-OFF: Clean về lý thuyết. 
  Thực tế: domains giao nhau, không thể tách hoàn toàn.
  (Data + Trade + Defense không thể fully separate trong thực tế)
```

**Model 3 — Layered Override Matrix (Khuyến nghị)**

```
Ma trận priority theo domain:

| Domain           | Supremacy AG        | Fallback         |
|------------------|---------------------|------------------|
| Military/Defense | NATO (in member)    | National Gov     |
| Trade            | WTO (binding)       | Bilateral treaty |
| Data Privacy     | Highest-standard AG | EU GDPR globally |
| Telecom/Spectrum | ITU                 | National regulator|
| Web Standards    | W3C                 | Market adoption  |
| Technical Std    | ISO/IEC             | National std body|
| Financial        | IMF/FATF            | National central bank|
| Faith/Cultural   | Individual choice   | Constitutional right|

R(AG_i, AG_j, X):
  domain_d = detect_domain(conflict)
  return OverrideMatrix[domain_d].supremacy_ag.rule

TRADE-OFF: Requires ongoing maintenance.
  Works well when domains clear.
  Fails at domain intersections.
```

---

## VI. Resolution Residual — Khi không có R

Khi không tìm được R → **3 outcomes có thể xảy ra:**

```
Outcome 1 — Compliance Segmentation:
  Actor X tách hoạt động theo jurisdiction.
  X_EU: tuân thủ GDPR  
  X_US: tuân thủ CLOUD Act
  Two separate operating entities.

Outcome 2 — Forum Shopping:
  Actor X chọn jurisdiction thuận lợi nhất.
  Register in lowest-regulation jurisdiction.
  Risk: regulatory arbitrage, future enforcement action.

Outcome 3 — Systemic Fragmentation:
  Actor X cannot operate in both jurisdictions.
  Must choose one or exit one market.
  Ví dụ: Some EU companies exited US market post-GDPR-CLOUD Act conflict.
```

---

## VII. MACM Summary — Key Properties

| Property | Value |
|----------|-------|
| Global Total Order | DOES NOT EXIST |
| Collision inevitability | CERTAIN for multi-jurisdiction actors |
| Minimum viable resolution | Domain Segmentation OR Layered Matrix |
| Worst case outcome | Systemic Fragmentation |
| Best case outcome | Treaty-based Resolution Framework |
| Required for Federation stability | Jurisdiction Vector declaration per Actor |

---

*CSA authored | infra/core/ara/g/csa/04-macm.md*
