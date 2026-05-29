# ARS — Authority Rights Set (Tập Quyền Thẩm Quyền AG)
> **Artifact:** `infra/core/ara/g/csa/09-ars-crd.md`
> **Author:** CSA v1.0 | **Status:** CANONICAL_DRAFT
> **Phụ thuộc:** `01-actor-ag.md`, `04-macm.md`

---

## I. Động lực

Trong `01-actor-ag.md` ta định nghĩa hai quyền tổng quát:
- `AR_ENFORCE` — cưỡng chế
- `AR_OVER_RIGHT` — tối thượng / rewrite quyền

**Hai quyền đó là không đủ** để mô hình hóa collision chính xác.

Khi EU va chạm với ITU trên domain dữ liệu viễn thông, không phải `AR_ENFORCE` đang đụng `AR_OVER_RIGHT` — mà là `AR_LEGISLATE(EU)` đang mâu thuẫn với `AR_DEFINE_STANDARD(ITU)` trong một domain giao nhau.

**CRD (Collision–Rights Decomposition)** phân rã `ARS_AG` thành **14 quyền nguyên tử** trên **6 lớp**, từ đó collision có thể được phân tích ở mức vector — không phải chỉ nhị phân "xung đột / không xung đột".

---

## II. Authority Rights Set (ARS)

```
ARS_AG = { AR_1, AR_2, ..., AR_14 }

Định nghĩa:
  ARS_AG(k) = tập 14 quyền, mỗi quyền có cường độ ∈ [0,1]
  Cường độ = 0 → AG không có quyền này
  Cường độ = 1 → AG có quyền tuyệt đối trong lĩnh vực này
```

---

## III. Sáu Lớp Quyền — 14 Quyền Nguyên Tử

---

### Lớp 1 — Normative Power (Quyền Chuẩn Tắc)

> *Quyền tạo ra và định nghĩa rules — tầng cao nhất về trí tuệ pháp lý*

#### AR_LEGISLATE — Quyền Lập Pháp

```
AR_LEGISLATE: AG → Rule_Space → Modified_Rule_Space

Định nghĩa: Ban hành luật, regulation, directive, chuẩn mực bắt buộc
            mà các Actor trong Jurisdiction(AG) phải tuân theo.

Tác động:   Rule_Space → Rule_Space ∪ {new_rule}
Phạm vi:    Jurisdiction(AG) (có thể extraterritorial)

Ví dụ:
  EU ban hành GDPR → AR_LEGISLATE(EU, data_privacy)
  US Quốc hội ban hành CLOUD Act → AR_LEGISLATE(US, data_access)
  VN ban hành Luật An ninh Mạng → AR_LEGISLATE(VN, cybersecurity)

Cường độ theo AG type:
  Sovereign Gov: 1.0  (full legislative power)
  Supranational: 0.9  (EU — strong but member-state delegated)
  Military Alliance: 0.2  (NATO — limited to internal protocols)
  Standards AG: 0.3  (ISO — technically "voluntary" but market-mandatory)
  Faith AG: 0.5  (religious law for members)
```

#### AR_INTERPRET — Quyền Tư Pháp / Diễn Giải

```
AR_INTERPRET: AG → Rule → Meaning(Rule)

Định nghĩa: Xác định nghĩa cuối cùng của rule khi có tranh chấp.
            Quyền này quan trọng hơn AR_LEGISLATE trong thực tế —
            "người viết luật không bằng người giải thích luật."

Tác động:   Meaning(Rule) → Modified_Meaning
Holder:     Judiciary (tòa án), appellate bodies, arbitration panels

Ví dụ:
  ECJ (EU Court of Justice) diễn giải GDPR
  US Supreme Court diễn giải FISA
  WTO Appellate Body diễn giải trade rules
  Al-Azhar diễn giải Sharia (Islamic law)

Phân biệt với AR_LEGISLATE:
  Legislature WRITES rule.
  Judiciary DEFINES rule's operative meaning.
  → AR_INTERPRET có thể effectively REWRITE rule mà không cần amend nó.
```

---

### Lớp 2 — Enforcement Power (Quyền Cưỡng Chế)

#### AR_ENFORCE — Quyền Cưỡng Chế Thực Thi

```
AR_ENFORCE: AG × NonCompliance → Sanction

Định nghĩa: Áp đặt hậu quả lên Actor không tuân thủ rule.
            Không cần consent của Actor.

Cơ chế:
  Administrative: fines, license revocation
  Criminal: prosecution, imprisonment
  Military: force (ultimate enforcement)
  Economic: asset freeze, market exclusion

Cường độ ≈ f(enforcement_capacity, rule_coverage)
```

#### AR_SANCTION — Quyền Trừng Phạt Có Mục Tiêu

```
AR_SANCTION: AG × Target → Targeted_Consequence

Phân biệt với AR_ENFORCE:
  AR_ENFORCE = phản ứng với vi phạm (reactive)
  AR_SANCTION = áp đặt proactive nhằm thay đổi hành vi (strategic)

Ví dụ:
  UN Security Council: Chương VII sanctions
  US OFAC: SDN list — blacklist entities
  EU: Targeted financial sanctions
  FIFA: Cấm thi đấu (sports sanction)
  Vatican: Excommunication (religious sanction)

Mức độ:
  Individual: ban, freeze, prosecution
  Organizational: dissolution, license revoke
  State: embargo, trade ban, diplomatic isolation
```

---

### Lớp 3 — Jurisdiction Power (Quyền Tài Phán)

#### AR_JURISDICT — Quyền Xác Lập Tài Phán

```
AR_JURISDICT: AG → Actor → Actor ∈ Jurisdiction(AG)

Định nghĩa: Tuyên bố và xác lập phạm vi quyền tài phán.
            "AG có quyền với Actor này."

Cơ sở tài phán:
  Territorial:   Actor ở trong lãnh thổ
  Nationality:   Actor là công dân/pháp nhân của AG
  Effects:       Hành động của Actor ảnh hưởng đến AG territory
  Protective:    Bảo vệ lợi ích quốc gia

Collision xảy ra khi:
  AR_JURISDICT(AG_i, X) ∩ AR_JURISDICT(AG_j, X) ≠ ∅
  → cả hai AG đều tuyên bố có quyền trên Actor X
```

#### AR_EXTRATERRITORIAL — Quyền Ngoại Lãnh Thổ

```
AR_EXTRATERRITORIAL: AG → Actor_outside_territory → Jurisdiction_extension

Định nghĩa: Áp dụng luật ngoài lãnh thổ vật lý của AG.
            Đây là nguồn gốc của phần lớn jurisdictional collision.

Ví dụ mạnh nhất:
  EU GDPR: Áp dụng cho BẤT KỲ entity nào xử lý dữ liệu EU citizen
           → kể cả công ty Mỹ, Trung Quốc, Việt Nam
  US CLOUD Act: Buộc công ty Mỹ giao nộp dữ liệu dù data ở đâu
  US OFAC: Secondary sanctions — phạt entity nước thứ ba giao dịch với target
  CN Cybersecurity Law: Dữ liệu "critical information infrastructure" phải ở CN

Brussels Effect:
  EU không cần AR_ENFORCE toàn cầu.
  Vì market size lớn, các MNC globally tự adopt EU standards
  → De-facto global standard-setting qua market mechanism
```

---

### Lớp 4 — Structural Override Power

#### AR_OVER_RIGHT — Quyền Tối Thượng Cơ Cấu

```
AR_OVER_RIGHT: AG → Rights(Actor_i) → Modified_Rights

Định nghĩa: Thay đổi, hạn chế, hoặc tái định nghĩa quyền
            của Actor trong jurisdiction. Meta-level right.

Phạm vi override:
  ownership_rules: Quốc hữu hóa, tịch thu tài sản
  liability_rules: Phá sản pháp lý, force majeure declarations
  operational_rules: Cấm hành vi cụ thể
  structural_rules: Cấm mô hình kinh doanh (antitrust breakup)
  identity_rules:  Citizenship revoke, legal status change

Ví dụ:
  EU AI Act: AR_OVER_RIGHT(EU) → cấm certain AI applications
  US Executive Order: AR_OVER_RIGHT(US) → hạn chế chip exports
  CN Data Law: AR_OVER_RIGHT(CN) → buộc data localization
  FATF blacklist: AR_OVER_RIGHT(FATF) → restrict financial operations
```

#### AR_REVOKE_EXISTENCE — Quyền Xóa Sổ

```
AR_REVOKE_EXISTENCE: AG → Actor_i → Actor_i ∈ Null_Domain

Định nghĩa: Tước giấy phép, giải thể pháp nhân, cấm hoàn toàn.
            Đây là quyền mạnh nhất trong structural override.

Ví dụ:
  Tòa án: Giải thể công ty (corporate dissolution)
  Cơ quan quản lý: Thu hồi banking license vĩnh viễn
  FIFA: Cấm quốc gia tham gia thi đấu vĩnh viễn
  Vatican: Excommunication (ban khỏi community)
  OFAC: Entity becomes effectively non-operational

Tính chất:
  Irreversible unless appeal mechanism exists
  Highest severity — threshold for use should be very high
  Must have due process (in rule-of-law systems)
```

---

### Lớp 5 — Economic Control Power

#### AR_TAX — Quyền Đánh Thuế

```
AR_TAX: AG → Actor → Economic_transfer_to_AG

Định nghĩa: Buộc Actor chuyển một phần giá trị kinh tế cho AG.
            Đây là AR_ENFORCE + Economic_flow_control kết hợp.

Dạng thuế:
  Income tax, VAT, corporate tax, customs duties,
  Digital services tax (DST), Carbon tax (CBAM)

Tranh chấp jurisdiction:
  Hai AG có thể cùng AR_TAX một Actor (double taxation)
  Giải quyết: Double Taxation Agreements (DTAs)
```

#### AR_FREEZE — Quyền Phong Tỏa Tài Sản

```
AR_FREEZE: AG → Assets(Actor) → Assets_Frozen

Định nghĩa: Ngăn Actor tiếp cận, chuyển nhượng, sử dụng tài sản.
            Khác AR_SANCTION ở chỗ AR_FREEZE là precision targeting tài sản.

Ví dụ:
  OFAC: Freeze USD accounts of SDN entities
  EU: Asset freeze for sanctioned individuals
  Court order: Freeze assets during litigation
  Central bank: Suspend bank license + freeze deposits
```

#### AR_LICENSE — Quyền Cấp Phép

```
AR_LICENSE: AG → Activity → Permitted(Actor | conditions)

Định nghĩa: Kiểm soát quyền truy cập vào hoạt động qua cơ chế cấp phép.
            Licensing = AR_JURISDICT + Economic_gate_keeping.

Ví dụ:
  Banking license (financial regulators)
  Telecom spectrum license (ITU + national regulators)
  Data processing license (China PIPL)
  Market approval (FDA drug approval, CE marking EU)
  Arms export license (ITAR/EAR US)
```

---

### Lớp 6 — Symbolic / Cultural Power

#### AR_DEFINE_STANDARD — Quyền Xác Lập Chuẩn Mực Kỹ Thuật

```
AR_DEFINE_STANDARD: AG → Technical_Domain → Standard

Định nghĩa: Xác lập baseline kỹ thuật / normative mà hệ sinh thái phải follow.
            Không có AR_ENFORCE trực tiếp nhưng có market lock-in effect.

Ví dụ:
  ISO 9001: Quality management — global adoption
  ITU IMT-2020: 5G standards
  W3C HTML/CSS: Web standards
  IEEE 802.11: WiFi standard
  IEC 61850: Power system communication

Power mechanism:
  Certification gate-keeping
  Interoperability requirement
  Procurement prerequisites
  "You can't sell here unless certified"
```

#### AR_EXCLUDE_MEMBERSHIP — Quyền Loại Trừ Thành Viên

```
AR_EXCLUDE_MEMBERSHIP: AG → Member → Member ∉ AG_ecosystem

Định nghĩa: Loại Actor khỏi hệ sinh thái mà AG quản lý.
            Với professional/sports AG, đây là punishment cao nhất.

Ví dụ:
  FIFA: Cấm quốc gia / câu lạc bộ / cầu thủ tham gia giải đấu
  SWIFT: Disconnect bank từ payment network
  UN: Expel member state (theoretical)
  EU: Suspend voting rights (Article 7 TEU)
  WTO: Withdraw concessions

Tác động thực tế:
  FIFA exclusion → toàn bộ football ecosystem bị ảnh hưởng
  SWIFT exclusion → Iran case — devastating economic effect
```

#### AR_NORMATIVE_OVERRIDE — Quyền Chuẩn Mực Văn Hóa / Tín Ngưỡng

```
AR_NORMATIVE_OVERRIDE: Faith_AG → Individual_Behavior → Overridden

Định nghĩa: Chuẩn mực tín ngưỡng / văn hóa override hành vi cá nhân
            dù không có AR_ENFORCE pháp lý.

Cơ chế:
  Internal moral conviction: Cá nhân tự áp đặt lên chính mình
  Social pressure: Cộng đồng enforces
  Religious authority: Fatwa, pastoral letter, religious ruling

Ví dụ collision:
  Riba prohibition (Islam) ↔ interest-based banking system
  Sabbath observance (Judaism) ↔ employment contract
  Halal requirements ↔ food regulations
  Caste system (Hinduism) ↔ equality laws

Tính đặc biệt:
  AR_NORMATIVE_OVERRIDE không cần territory
  Không cần legal enforcement
  Hiệu lực TRONG TÂM LÝ cá nhân — không thể "enforce away"
```

---

## IV. Ba Tier AG và ARS mapping

```
TIER 1 — SOVEREIGN POLITICAL AG
  Has: AR_LEGISLATE, AR_INTERPRET, AR_ENFORCE, AR_SANCTION,
       AR_JURISDICT, AR_EXTRATERRITORIAL, AR_OVER_RIGHT,
       AR_REVOKE_EXISTENCE, AR_TAX, AR_FREEZE, AR_LICENSE
  May have (partial): AR_DEFINE_STANDARD, AR_EXCLUDE_MEMBERSHIP
  Typically lacks: AR_NORMATIVE_OVERRIDE

TIER 2 — SUPRANATIONAL / MILITARY AG
  Strong: AR_ENFORCE (NATO: coercive), AR_SANCTION,
          AR_JURISDICT (within alliance), AR_OVER_RIGHT (partial)
  Moderate: AR_LEGISLATE (delegated by member states),
            AR_INTERPRET (alliance tribunals)
  Weak: AR_TAX, AR_LICENSE, AR_EXTRATERRITORIAL

TIER 3 — NORMATIVE / STANDARDS / FAITH AG
  Strong: AR_DEFINE_STANDARD, AR_EXCLUDE_MEMBERSHIP,
          AR_NORMATIVE_OVERRIDE (Faith AG only)
  Moderate: AR_INTERPRET (standards interpretation),
            AR_LICENSE (certification body)
  Weak/None: AR_LEGISLATE, AR_OVER_RIGHT, AR_REVOKE_EXISTENCE (legally),
             AR_TAX, AR_FREEZE
```

---

## V. CRD — Collision–Rights Decomposition

Khi hai AG va chạm, ta không chỉ nói "AG_i vs AG_j" mà phân tích cụ thể:

```
Collision(AG_i, AG_j) = ARS_i ∩ ARS_j | same_domain | conflicting_rule

Vector va chạm:
  ARS_i ∩ ARS_j = tập các quyền cả hai AG đều có trong domain
  conflicting_rule = rule của cả hai khác nhau

Collision Intensity ở right r, domain d:
  CI(r, d) = |ARS_i(r,d) - ARS_j(r,d)| × Exposure(MNA, d)

Total Collision Intensity:
  TCI(AG_i, AG_j) = Σ_{r,d} CI(r, d)
```

### Ví dụ CRD — EU vs US (Data Domain)

```
Domain: data_privacy

ARS_EU(data) = {
  AR_LEGISLATE:       0.9  (GDPR),
  AR_INTERPRET:       0.85 (ECJ rulings),
  AR_ENFORCE:         0.8  (DPA fines up to 4% global turnover),
  AR_OVER_RIGHT:      0.7  (can require data architecture changes),
  AR_EXTRATERRITORIAL:0.9  (GDPR applies to non-EU entities),
}

ARS_US(data) = {
  AR_LEGISLATE:       0.8  (CLOUD Act, FISA),
  AR_ENFORCE:         0.85 (DOJ subpoenas, FBI warrants),
  AR_EXTRATERRITORIAL:0.9  (CLOUD Act has global reach),
  AR_SANCTION:        0.7  (OFAC can freeze assets of non-compliant entities),
}

Collision rights = AR_LEGISLATE + AR_ENFORCE + AR_EXTRATERRITORIAL
→ Cả hai AG đều có quyền này, NHƯNG rule ngược nhau:
  EU: "Protect data → restrict access"
  US: "National security → compel access"

TCI(EU, US, data) = HIGH → cần ARM_G resolution
```

### Ví dụ CRD — EU vs ISO (Technical Standards)

```
Domain: technical_standards

ARS_EU(tech) = {
  AR_LEGISLATE:     0.9  (mandatory CE marking, ETSI standards),
  AR_OVER_RIGHT:    0.7  (can ban non-compliant products from EU market),
  AR_LICENSE:       0.8  (market authorization required),
}

ARS_ISO(tech) = {
  AR_DEFINE_STANDARD: 0.95 (ISO sets global baseline),
  AR_EXCLUDE_MEMBERSHIP: 0.7 (can exclude national bodies),
  AR_LEGISLATE:       0.2  (voluntary in principle),
}

Collision: AR_DEFINE_STANDARD(ISO) ≠ AR_LEGISLATE(EU) khi EU mandate
           ETSI standard (EU-specific) diverges from ISO baseline
→ MNA phải comply với BOTH hoặc choose one market

TCI(EU, ISO, tech) = MEDIUM (EU can absorb via adoption of ISO as baseline,
                              but may diverge in specific domains)
```

---

## VI. LA1 AG_Binding — Extended Format

Với CRD, mỗi LA1 phải khai báo không chỉ **AG nào** mà còn **quyền nào** của AG đang áp dụng:

```yaml
la1.ag_binding:
  - ag: "ag:union.EU"
    active_rights:
      AR_LEGISLATE:         { domains: [data, competition, trade], strength: 0.9 }
      AR_ENFORCE:           { domains: [data, competition], strength: 0.8 }
      AR_EXTRATERRITORIAL:  { domains: [data], strength: 0.9 }
      AR_OVER_RIGHT:        { domains: [AI, digital_markets], strength: 0.7 }
      AR_LICENSE:           { domains: [financial, telecom], strength: 0.8 }

  - ag: "ag:std.ITU"
    active_rights:
      AR_DEFINE_STANDARD:   { domains: [telecom, spectrum], strength: 0.95 }
      AR_LICENSE:           { domains: [spectrum_allocation], strength: 0.7 }
      AR_EXCLUDE_MEMBERSHIP:{ domains: [telecom_ecosystem], strength: 0.6 }

  - ag: "ag:intl.FATF"
    active_rights:
      AR_DEFINE_STANDARD:   { domains: [aml_cft], strength: 0.85 }
      AR_EXCLUDE_MEMBERSHIP:{ domains: [correspondent_banking], strength: 0.8 }
      AR_SANCTION:          { domains: [financial_access], strength: 0.75 }
```

---

## VII. Tóm tắt — 14 Quyền + 3 Tier Matrix

```
                L    I    E    Sn   Jd   Ex   Ov   Rv   Tx   Fr   Li   Ds   Em   No
                ─────────────────────────────────────────────────────────────────────
Sovereign Gov   1.0  0.9  1.0  0.8  1.0  0.6  1.0  1.0  1.0  1.0  1.0  0.3  0.5  0.1
EU (Union)      0.9  0.85 0.8  0.7  0.9  0.9  0.7  0.6  0.5  0.8  0.8  0.7  0.3  0.0
US Gov          1.0  0.9  0.95 0.9  0.95 0.9  0.9  0.9  1.0  0.95 0.9  0.5  0.2  0.0
NATO            0.2  0.2  0.95 0.8  0.7  0.3  0.6  0.3  0.0  0.6  0.2  0.2  0.4  0.0
ISO             0.2  0.3  0.1  0.1  0.3  0.1  0.0  0.0  0.0  0.0  0.7  0.95 0.7  0.0
ITU             0.3  0.3  0.2  0.2  0.4  0.2  0.1  0.0  0.0  0.0  0.8  0.95 0.6  0.0
W3C             0.1  0.2  0.1  0.1  0.1  0.0  0.0  0.0  0.0  0.0  0.3  0.9  0.5  0.0
FIFA            0.3  0.3  0.6  0.6  0.4  0.0  0.3  0.5  0.0  0.2  0.3  0.2  0.9  0.0
FATF            0.3  0.3  0.5  0.7  0.5  0.3  0.4  0.3  0.0  0.5  0.4  0.3  0.8  0.0
Islam (AG)      0.5  0.7  0.3  0.4  0.0  0.0  0.3  0.2  0.0  0.0  0.0  0.2  0.5  0.95
Vatican         0.4  0.6  0.2  0.3  0.0  0.0  0.2  0.3  0.0  0.0  0.0  0.2  0.5  0.85
─────────────────────────────────────────────────────────────────────────────────────
L=Legislate I=Interpret E=Enforce Sn=Sanction Jd=Jurisdict Ex=Extraterritorial
Ov=OverRight Rv=RevokeExist Tx=Tax Fr=Freeze Li=License Ds=DefineStandard
Em=ExcludeMembership No=NormativeOverride
```

---

*CSA authored | `infra/core/ara/g/csa/09-ars-crd.md`*
