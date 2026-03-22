# Actor AG — Authority Governance
> **Artifact:** `infra/core/ara/g/csa/01-actor-ag.md`
> **CSA Author:** CSA v1.0 | **Status:** CANONICAL_DRAFT

---

## I. Định nghĩa

**Actor AG (Authority Governance)** là **super-actor** nằm ở tầng chủ quyền tối thượng trong HKT Federation. AG không tham gia vào algebra ownership thông thường — AG tồn tại **ngoài** và **bao trùm** federation.

```
AG ∉ {A1, AO, AC, HI, AIA, Swarm}
AG ⊃ Federation
AG có khả năng rewrite quy tắc của mọi Actor khác
```

### Công thức định danh

```
AG = (AID_ag, Domain, Power, Enforcement, Jurisdiction_Scope, Override_Depth)
```

| Field | Ý nghĩa |
|-------|---------|
| `AID_ag` | Authority Identity — định danh AG trong global registry |
| `Domain` | Lĩnh vực thẩm quyền (trade, data, military, standards...) |
| `Power` | Mức AR_OVER_RIGHT (0–10 scale) |
| `Enforcement` | Mức AR_ENFORCE — khả năng cưỡng chế thực tế |
| `Jurisdiction_Scope` | Phạm vi địa lý / thành viên áp dụng |
| `Override_Depth` | Số tầng governance mà AG có thể override |

---

## II. Taxonomy AG

### II.1 Sovereign Political AG (Chính phủ / Quốc gia)

**Đặc trưng:**
- Lãnh thổ xác định, dân số xác định
- Có hệ thống pháp luật riêng (legislature + judiciary)
- AR_ENFORCE mạnh nhất trong phạm vi lãnh thổ
- Có quân đội / cảnh sát thực thi

**Ví dụ thực thể:**

| AG | AID | Phạm vi |
|----|-----|---------|
| Việt Nam | `ag:gov.VN` | Lãnh thổ VN + công dân VN ở nước ngoài |
| United States | `ag:gov.US` | Lãnh thổ US + extraterritorial reach |
| China | `ag:gov.CN` | Lãnh thổ CN + OFAC-equivalent |
| India | `ag:gov.IN` | Lãnh thổ IN |
| European Union | `ag:union.EU` | 27 quốc gia thành viên + EEA |

**Đặc điểm EU:** Là **sovereign union** — có lãnh thổ liên kết, AR_ENFORCE được ủy quyền từ member states. EU có override trên member states trong domain được ủy quyền (data, trade, competition).

### II.2 Military Alliance AG (Liên minh Quân sự)

**Đặc trưng:**
- Không có lãnh thổ riêng
- AR_ENFORCE = coercive force thực sự
- Override luật nội bộ thành viên khi tình trạng chiến tranh
- Quyết định theo consensus / qualified majority

**Ví dụ:**

| AG | AID | Phạm vi |
|----|-----|---------|
| NATO | `ag:alliance.NATO` | 32 thành viên + Article 5 trigger zone |
| CSTO | `ag:alliance.CSTO` | CIS members |
| AUKUS | `ag:alliance.AUKUS` | AU + UK + US |

**Đặc điểm:** AR_ENFORCE của NATO > quốc gia thành viên trong phạm vi Article 5. Nhưng AR_OVER_RIGHT ở bình thường thấp hơn EU trong domain kinh tế.

### II.3 Standards AG (Tổ chức Tiêu chuẩn Quốc tế)

**Đặc trưng:**
- Không có cưỡng chế trực tiếp
- Quyền lực qua **adoption dependency** — nếu không tuân thủ thì không tiếp cận được thị trường
- AR_ENFORCE = soft enforcement (market exclusion)
- Thành viên là quốc gia hoặc tổ chức ngành

**Ví dụ:**

| AG | AID | Domain |
|----|-----|--------|
| ISO | `ag:std.ISO` | Hệ thống quản lý, quy trình |
| IEC | `ag:std.IEC` | Kỹ thuật điện & điện tử |
| ITU | `ag:std.ITU` | Viễn thông, tần số |
| W3C | `ag:std.W3C` | Web standards |
| IEEE | `ag:std.IEEE` | Kỹ thuật điện, máy tính |

**Đặc điểm:** Standards AG có AR_ENFORCE yếu nhưng AR_OVER_RIGHT rất cao trong domain kỹ thuật vì chuẩn hóa tạo ra **technical lock-in**.

### II.4 Trade & Finance AG (Tổ chức Thương mại & Tài chính)

**Đặc trưng:**
- AR_ENFORCE qua economic sanctions, tariffs, exclusion
- Thành viên là quốc gia
- Domain-specific: trade, finance, development

**Ví dụ:**

| AG | AID | Domain |
|----|-----|--------|
| WTO | `ag:intl.WTO` | Thương mại hàng hóa & dịch vụ |
| IMF | `ag:intl.IMF` | Ổn định tài chính, điều kiện vay |
| World Bank | `ag:intl.WB` | Phát triển, tài trợ |
| FATF | `ag:intl.FATF` | Chống rửa tiền, tài chính |

### II.5 Professional / Sports AG (Liên đoàn Chuyên môn)

**Đặc trưng:**
- Cưỡng chế membership exclusion (cấm thi đấu, cấm hành nghề)
- Không có chủ quyền lãnh thổ
- AR_ENFORCE mạnh trong domain nghề nghiệp

**Ví dụ:**

| AG | AID | Domain |
|----|-----|--------|
| FIFA | `ag:pro.FIFA` | Bóng đá toàn cầu |
| IOC | `ag:pro.IOC` | Olympic |
| IATA | `ag:pro.IATA` | Hàng không dân dụng |
| WHO | `ag:intl.WHO` | Y tế toàn cầu |

### II.6 Cultural / Religious AG (Liên minh Tín ngưỡng & Văn hóa)

**Đặc trưng:**
- Không có lãnh thổ pháp lý nhà nước
- **Normative override** trên cá nhân — mạnh hơn mọi luật pháp trong tâm thức thành viên
- AR_ENFORCE = xã hội hóa, excommunication, fatwa, shunning
- Domain = đạo đức, hôn nhân, thực phẩm, lịch, nghi lễ

**Ví dụ:**

| AG | AID | Thành viên ước tính |
|----|-----|---------------------|
| Islam (Sunni/Shia) | `ag:faith.ISLAM` | 1.9 tỷ |
| Christianity (Catholic/Protestant) | `ag:faith.CHRIST` | 2.4 tỷ |
| Hinduism | `ag:faith.HINDU` | 1.2 tỷ |
| Buddhism | `ag:faith.BUDDH` | 500 triệu |
| Judaism | `ag:faith.JUDAH` | 15 triệu |

**Đặc điểm:** Religious AG có AR_OVER_RIGHT trên **Identity Collision** (mâu thuẫn luật quốc gia vs giáo luật). Ví dụ: Muslim không thể nhận lãi suất (Riba prohibition) — xung đột với hệ thống tài chính tây phương.

### II.7 Corporate Alliance AG (MNC Layer)

**Đặc trưng:**
- Không sovereign về pháp lý
- Nhưng có **economic override effect** — khả năng áp đặt điều kiện kinh tế
- AR_ENFORCE qua market power, supply chain control, platform exclusion

**Ví dụ:**

| AG | AID | Economic Power |
|----|-----|----------------|
| OPEC+ | `ag:corp.OPEC` | Energy pricing |
| Big Tech platforms | `ag:corp.BIGTECH` | Digital market |
| SWIFT | `ag:corp.SWIFT` | Cross-border payment |

---

## III. Hai Quyền Đặc Biệt

### III.1 AR_ENFORCE — Quyền Cưỡng Chế

```
AR_ENFORCE: AG → Actor_i (không cần consent của Actor_i)
```

**Định nghĩa:** AG có thể áp đặt các hành động lên Actor mà **không cần** Actor đó đồng ý.

**Các hình thức AR_ENFORCE:**

| Hình thức | Mô tả | Áp dụng bởi |
|-----------|-------|-------------|
| `enforce.penalty` | Phạt tiền, tịch thu tài sản | Gov AG |
| `enforce.suspend` | Đình chỉ quyền hoạt động | Gov AG, Pro AG |
| `enforce.dissolve` | Giải thể entity hoàn toàn | Gov AG |
| `enforce.sanction` | Cô lập kinh tế, embargo | Gov AG, WTO, IMF |
| `enforce.exclude` | Loại khỏi tổ chức/thị trường | All AG types |
| `enforce.mandate` | Bắt buộc thực hiện hành động | Gov AG, Standards AG |
| `enforce.coerce` | Cưỡng bức vật lý (quân sự/cảnh sát) | Gov AG, NATO |

**Tính chất:**
```
AR_ENFORCE là UNILATERAL — AG không cần:
  - Consent của Actor_i
  - Approval từ A1/AO/AN
  - Phê chuẩn của HI trong Federation

AR_ENFORCE chỉ bị giới hạn bởi:
  - AG_k khác có jurisdiction mạnh hơn
  - Multi-AG treaty agreements
  - Practical enforcement capacity
```

### III.2 AR_OVER_RIGHT — Quyền Tối Thượng

```
AR_OVER_RIGHT: Rights(Actor_i) → Modified_Rights
```

**Định nghĩa:** AG có thể **thay đổi, hủy bỏ hoặc tái định nghĩa** quyền của bất kỳ Actor nào trong jurisdiction.

**Các hình thức AR_OVER_RIGHT:**

| Hình thức | Mô tả | Ví dụ thực tế |
|-----------|-------|---------------|
| `over.ownership` | Thay đổi ownership rule | Quốc hữu hóa, tịch thu |
| `over.liability` | Thay đổi liability mapping | Phá sản pháp lý, bailout |
| `over.wrapper` | Hủy bỏ authority wrapper A1 | Giải thể công ty |
| `over.swarm` | Cấm hoặc quy định Swarm model | Luật AI, antitrust |
| `over.ara` | Thay đổi action rights của Actor | Lệnh cấm kinh doanh |
| `over.identity` | Thay đổi định danh pháp lý | Quốc tịch, citizenship revoke |

**Tính chất — Meta-level:**
```
AR_OVER_RIGHT vận hành ở meta-level.
Trong khi ARA actions vận hành TRONG hệ thống,
AR_OVER_RIGHT có thể:
  - Rewrite rule của hệ thống
  - Invalidate existing ARA grants
  - Force reallocation của cả Ownership + Liability

Ví dụ:
  GDPR (EU) → AR_OVER_RIGHT → buộc mọi Actor có EU data
              phải rewrite data handling ARA
  Embargo US → AR_OVER_RIGHT → hủy bỏ mọi ar-license
               đã cấp cho entities trong danh sách SDN
```

---

## IV. Tác động lên Ownership × Liability Algebra

Trong federation thông thường, invariant được bảo toàn:
```
∑ Ownership = ∑ Liability  [LOCAL INVARIANT]
```

Khi AG can thiệp:
```
Ownership' ≠ Ownership_before
Liability' ≠ Liability_before

→ Nhưng AG thiết lập sovereign-level invariant:
  ∑ Ownership_sovereign = ∑ Liability_sovereign  [SOVEREIGN INVARIANT]
  ở cấp độ cao hơn, không phải cấp federation nội bộ
```

**Sovereign Override Theorem:**

> Ownership × Liability invariance trong federation chỉ được đảm bảo nếu:
> `Federation ⊆ Jurisdiction(AG)` **và** `all_algebraic_mappings ≼ AG_rule`
>
> Nếu AG can thiệp và thay đổi rules, **residual risk allocation có thể invalid**.

---

## V. Phân tầng quyền lực — Formal

```
Layer 3 SOVEREIGN:  AG
                    ↕ AR_ENFORCE + AR_OVER_RIGHT
                    ↓ (AG overrides, không bị override ngược)
Layer 2 GOVERNANCE: A1 / AO / AN / GA1 / RA1 / LA1
                    ↕ Ownership × Liability algebra
                    ↓
Layer 1 OPERATIONAL: A2 / A3 / AC / HI / AIA / UFP particles

Quan hệ: AG ≻ Layer2 ≻ Layer1
AG ∉ algebra. AG ∈ meta-algebra.
```

---

## VI. Jurisdiction Binding Constraint

Mỗi A1 wrapper trong federation PHẢI khai báo jurisdiction binding:

```
A1.jurisdiction_binding:
  ag_list: [ag:gov.VN, ag:gov.EU, ag:std.ISO]
  primary: ag:gov.VN           # AG có thẩm quyền cao nhất với A1 này
  compliance_required: true
  override_depth: 2            # AG có thể override 2 tầng xuống

→ Nếu ag:gov.EU ban hành luật mới trong domain data:
  A1.ara → auto-flag for review
  Compliance engine → validate residual risk
  Nếu conflict → escalate to GA1
```

---

## VII. AG trong HKT Federation — Design Principles

**Principle 1 — AG không ở trong cùng vertex set:**
AG không phải node trong Federation graph. AG là **external authority** với edges unidirectional vào Federation.

**Principle 2 — AG không bị governed bởi HI:**
HI (Human Intelligence) trong HKT là sovereign trong Federation nội bộ. Nhưng HI vẫn là công dân/thành viên của AG. AG ≻ HI về mặt pháp lý ngoại cảnh.

**Principle 3 — AG change phải được monitored:**
Federation cần `AG_Change_Monitor` — hệ thống phát hiện khi AG thay đổi rules → trigger compliance review.

**Principle 4 — Không tồn tại Global Total Order:**
Không có AG nào có jurisdiction toàn cầu tuyệt đối. Collision giữa các AG là tất yếu. Federation phải có Collision Resolution Mechanism (xem `04-macm.md`).

---

*CSA authored | Phê duyệt: hi.t3g*
