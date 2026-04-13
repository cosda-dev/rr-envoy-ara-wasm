# CSA Audit Report — Actor Right Actions (ARA) trên UFP
> **Người thực hiện:** CSA (Chief System Architect)
> **Artifact:** `15-csa-audit-ara-ufp.md`
> **Version:** v1.0 | **Status:** CANONICAL_DRAFT
> **Phương pháp:** Triple-axis alignment — Civil Law × Rust Safety × HKT Operational

---

## I. FRAMEWORK — Ba Trục Căn Chỉnh

Trước khi audit từng particle, cần xây dựng **bộ khung chuẩn** từ ba trục:

---

### Trục 1 — Luật Dân Sự (Civil Law Property Rights)

Quyền sở hữu trong luật La Mã / dân sự chia thành ba thành phần:

```
DOMINIUM (Quyền Sở Hữu Tuyệt Đối)
  ├── USUS      — Quyền sử dụng (dùng đúng mục đích của vật)
  ├── FRUCTUS   — Quyền hưởng dụng (thu lợi từ vật: cho thuê, bán output)
  └── ABUSUS    — Quyền định đoạt (biến đổi, tiêu hủy, chuyển nhượng)

QUYỀN NHÂN THÂN (Moral Rights — Không thể chuyển nhượng)
  ├── Right of Attribution  — Quyền đứng tên tác giả
  ├── Right of Integrity    — Quyền bảo vệ sự toàn vẹn tác phẩm
  └── Right of Disclosure   — Quyền quyết định công bố

QUYỀN TÀI SẢN (Economic Rights — Có thể license/transfer)
  ├── Quyền tái tạo (reproduce)
  ├── Quyền phân phối (distribute)
  └── Quyền cấp phép (license to others)

IUS EXCLUDENDI (Quyền Loại trừ) — Cấm người khác sử dụng
```

### Trục 2 — Rust Memory Safety Model

```
T           = owned value        → ar-own (full dominium)
&mut T      = exclusive mutable  → ar-write (with lifetime/lease)
&T          = shared immutable   → ar-read (Sync)
T.clone()   = explicit copy      → ar-refine / ar-extend
move T      = transfer ownership → ar-transfer
drop(T)     = destructor         → ar-seal (permanent) / ar-destroy (erasure)
Send        = cross-context      → ar-teleport
Fn/FnMut    = callable           → ar-execute
lifetime 'a = bounded borrow     → ar-delegate (time-bounded lease)
```

### Trục 3 — Canonical AR Action Set

Từ hai trục trên, ta derive **16 AR Actions** chuẩn:

| Code | Action | Legal Basis | Rust Analogy | Risk Level |
|------|--------|-------------|--------------|------------|
| **R01** | `ar-read` | Usus (quan sát) | `&T` (shared ref) | 🟢 LOW |
| **R02** | `ar-read-meta` | Usus (metadata only) | `&T` partial | 🟢 LOW |
| **R03** | `ar-write` | Usus (biến đổi nội dung) | `&mut T` exclusive | 🟡 MED |
| **R04** | `ar-execute` | Usus (vận hành) | `Fn/FnMut` call | 🔴 CRITICAL |
| **R05** | `ar-execute-sb` | Usus (sandbox only) | `Fn` in isolated scope | 🟠 HIGH |
| **R06** | `ar-refine` | Fructus (tạo version cải tiến cùng type) | `Clone` + modify | 🟡 MED |
| **R07** | `ar-extend` | Fructus (tạo particle con, type khác) | `Deref` + new scope | 🟡 MED |
| **R08** | `ar-copyright` | Moral Right (đứng tên, bất khả nhượng) | N/A (Rust has none) | 🔒 IMMUTABLE |
| **R09** | `ar-license` | Economic IP (cấp phép cho bên khác) | `Arc<T>` shared | 🟡 MED |
| **R10** | `ar-connect` | Economic IP (tạo dep edge → particle) | `Sync` (ref safe) | 🟢 LOW |
| **R11** | `ar-teleport` | Economic IP (QITE semantic projection) | `Send` (cross-ctx) | 🟢 LOW |
| **R12** | `ar-delegate` | Abusus (ủy quyền, max depth=1) | lifetime `'a` grant | 🟡 MED |
| **R13** | `ar-revoke` | Ius Excludendi (thu hồi quyền đã cấp) | lifetime ends | 🟡 MED |
| **R14** | `ar-promote` | Governance (advance lifecycle status) | `impl Upgrade` | 🟡 MED |
| **R15** | `ar-transfer` | Abusus (chuyển sở hữu) | `move T` | 🟠 HIGH |
| **R16** | `ar-seal` | Abusus/Final (đóng băng vĩnh viễn) | `drop(T)` permanent | 🔴 CRITICAL |
| **R17** | `ar-destroy` | Abusus (xóa, chỉ pre-seal) | `drop(T)` + erase | 🔴 CRITICAL |
| **R18** | `ar-audit` | Governance (đọc audit trail) | Debug trait | 🟢 LOW |

> **ar-own** = bundle của tất cả actions trên. Không xuất hiện riêng lẻ — là shorthand cho "owner holds all applicable rights."

---

### Actor Taxonomy

| Symbol | Mô tả | Trust Level |
|--------|-------|-------------|
| `a:hi.sovereign` | HI Sovereign — T3G/CEO | ABSOLUTE |
| `a:hi` | Bất kỳ Human Intelligence nào | HIGH |
| `a:owner` | Actor đang giữ ar-own (có thể là AIA nếu được transfer) | HIGH |
| `a:creator` | Actor tạo ra particle (moral right holder) | HIGH |
| `a:aia.expert` | AIA được certify trong domain | MED-HIGH |
| `a:aia` | Bất kỳ AIA actor nào | MED |
| `a:team` | Actors trong cùng project/domain scope | MED |
| `a:authorized` | Actor có explicit grant cho action cụ thể | VARIES |
| `a:public` | Bất kỳ actor nào có system access | LOW |
| `a:sys.apc` | APE Compiler — system automation | SYSTEM |
| `a:sys.canonical` | Canonical Authority (post-seal owner) | SYSTEM |
| `a:sys.auditor` | Audit subsystem | SYSTEM |

---

## II. AUDIT TABLE — Từng UFP Particle

**Ký hiệu trong bảng:**

| Symbol | Nghĩa |
|--------|-------|
| ✅ | Granted — default cho actor được liệt kê |
| ⚠️ | Conditional — có điều kiện/ràng buộc |
| ❌ | Never — không bao giờ cấp |
| 🔒 | Immutable — gắn với creator, không chuyển nhượng |
| `—` | Not applicable (không áp dụng cho type này) |

---

### 2.1 RIP — Raw Idea Particle (Ý tưởng thô)

> **Bản chất:** Contribution lane only. Chưa validated, chưa có cấu trúc.
> **Legal analogy:** Bản nháp cá nhân trước khi công bố — chưa là "tác phẩm" theo luật IP.
> **Rust analogy:** `let mut idea = String::new();` — local, chưa được expose.

| Action | Holder mặc định | Ràng buộc bắt buộc | CSA Verdict |
|--------|-----------------|-------------------|-------------|
| `ar-read` | `a:team` | RIP là raw — không nên public trước khi creator sẵn sàng | ✅ team scope |
| `ar-read-meta` | `a:public` | Tags/type thôi, không phải content | ✅ public |
| `ar-write` | `a:creator` | **Exclusive.** Không ai khác được ghi vào RIP của người khác | ✅ creator only |
| `ar-execute` | — | RIP không có execution semantics | ❌ NEVER |
| `ar-execute-sb` | — | — | ❌ NEVER |
| `ar-refine` | `a:creator`, `a:hi` | Tạo LIP mới với parent_pid = RIP.pid. KHÔNG sửa RIP gốc | ⚠️ creates new particle |
| `ar-extend` | ❌ | RIP quá thô. Không có cấu trúc để extend | ❌ NEVER |
| `ar-copyright` | `a:creator` 🔒 | Moral right. Gắn vĩnh viễn với creator dù ownership transfer | 🔒 non-transferable |
| `ar-license` | `a:owner` | Chỉ sau khi creator grant quyền này | ⚠️ owner-gated |
| `ar-connect` | `a:team` | Dep edges từ team scope. Public quá sớm gây noise trong KGI | ⚠️ team scope |
| `ar-teleport` | ❌ | RIP chưa stable. Teleport sẽ project garbage | ❌ không cho đến khi ≥ candidate |
| `ar-delegate` | `a:owner` | Depth limit = 1. Delegate không được re-delegate | ⚠️ depth=1 |
| `ar-revoke` | `a:owner` | Chỉ owner mới revoke được | ✅ owner only |
| `ar-promote` | `a:creator`, `a:hi` | Promote RIP → LIP/KIP. Phải kèm structured content | ⚠️ requires content upgrade |
| `ar-transfer` | `a:owner` | Chuyển ownership. creator's ar-copyright vẫn giữ | ⚠️ copyright preserved |
| `ar-seal` | `a:owner`, `a:hi` | Không khuyến khích seal RIP — nên promote trước | ⚠️ discouraged (seal without promote) |
| `ar-destroy` | `a:owner` | Xóa draft. Yêu cầu: chưa có dep edges pointing IN | ⚠️ no-in-deps required |
| `ar-audit` | `a:owner`, `a:hi` | MLB events + ARA change history | ✅ owner + HI |

**CSA Finding RIP:** `ar-teleport` phải bị block ở RIP. RIP là ý tưởng chưa được kiểm chứng — project nó vào context khác có thể gây suy luận sai trong pipeline.

---

### 2.2 LIP — Logic Intent Particle (Đề xuất logic)

> **Bản chất:** Có cấu trúc hơn RIP, đại diện cho intent/proposal. Vẫn mutable.
> **Legal analogy:** Bản thảo proposal — đã có hình thức nhưng chưa được approve.
> **Rust analogy:** `&mut proposal` — đang trong phase review, exclusive write.

| Action | Holder mặc định | Ràng buộc | CSA Verdict |
|--------|-----------------|-----------|-------------|
| `ar-read` | `a:public` | LIP là public proposal — cần được đọc rộng rãi để nhận feedback | ✅ public |
| `ar-read-meta` | `a:public` | — | ✅ public |
| `ar-write` | `a:creator`, `a:authorized` | Cần exclusive lease. Nếu đang có ar-operate lease → block | ⚠️ lease required |
| `ar-execute` | — | — | ❌ NEVER |
| `ar-execute-sb` | — | — | ❌ NEVER |
| `ar-refine` | `a:creator`, `a:aia.expert`, `a:hi` | Tạo LIP v2 mới. Parent lineage preserved. Attribution mandatory | ⚠️ attribution required |
| `ar-extend` | ❌ | LIP không extend — promote lên KIP thay thế | ❌ use ar-promote instead |
| `ar-copyright` | `a:creator` 🔒 | Moral right gắn với creator dù ai là owner | 🔒 non-transferable |
| `ar-license` | `a:owner` | — | ✅ owner |
| `ar-connect` | `a:public` | LIP là public reference target | ✅ public |
| `ar-teleport` | `a:authorized` | Cho phép nhìn LIP dưới góc nhìn khác. Cần authorization vì LIP chưa stable | ⚠️ authorized only |
| `ar-delegate` | `a:owner` | Max depth=1 | ⚠️ depth=1 |
| `ar-revoke` | `a:owner` | — | ✅ owner |
| `ar-promote` | `a:creator`, `a:hi`, `a:aia.expert` | Promote LIP → KIP. Cần structured content + deps | ⚠️ content threshold |
| `ar-transfer` | `a:owner` | ar-copyright giữ nguyên | ⚠️ copyright preserved |
| `ar-seal` | `a:owner`, `a:hi` | Seal LIP → frozen. Không promote được nữa | ⚠️ blocks promotion |
| `ar-destroy` | `a:owner` | Chỉ nếu chưa có in-edges + chưa seal | ⚠️ |
| `ar-audit` | `a:owner`, `a:hi`, `a:authorized` | — | ✅ |

**CSA Finding LIP:** `ar-extend` bị block là ĐÚNG — LIP có con đường promote rõ ràng lên KIP. Cho phép extend sẽ tạo ra particle tree hỗn loạn.

---

### 2.3 KIP — Knowledge Insight Particle (Tri thức đã đúc kết)

> **Bản chất:** Insight có giá trị, đã qua review. Gần với tác phẩm trí tuệ được bảo vệ.
> **Legal analogy:** Bài báo đã peer-review, trước khi publish — có IP protection đầy đủ.
> **Rust analogy:** `Arc<KnowledgeInsight>` — shared, reference-counted, immutable preferred.

| Action | Holder mặc định | Ràng buộc | CSA Verdict |
|--------|-----------------|-----------|-------------|
| `ar-read` | `a:public` | KIP là công khai — đây là mục đích của nó | ✅ public |
| `ar-read-meta` | `a:public` | — | ✅ public |
| `ar-write` | `a:creator` ONLY | Cực kỳ hạn chế. Chỉ creator được sửa KIP của mình. Mỗi write tạo new FEH → MLB records | ⚠️ creator + FEH-versioned |
| `ar-execute` | — | — | ❌ NEVER |
| `ar-execute-sb` | — | — | ❌ NEVER |
| `ar-refine` | `a:hi`, `a:aia.expert` | Tạo KIP phiên bản cải tiến. KHÔNG sửa KIP gốc. Original intact. | ⚠️ non-destructive, attribution |
| `ar-extend` | `a:hi`, `a:aia.expert` | Tạo specialized KIP với deps trỏ về KIP này | ⚠️ domain expertise required |
| `ar-copyright` | `a:creator` 🔒 | **Moral right — tuyệt đối không chuyển nhượng.** Dù owner là ai, tên creator luôn gắn với KIP | 🔒 absolute |
| `ar-license` | `a:owner` | Owner có thể cấp phép sử dụng KIP | ✅ owner |
| `ar-connect` | `a:public` | KIP là foundation knowledge — cần được reference rộng rãi | ✅ public |
| `ar-teleport` | `a:public` | KIP ổn định đủ để project | ✅ public |
| `ar-delegate` | `a:owner` | max depth=1, scope-limited | ⚠️ scope must be specified |
| `ar-revoke` | `a:owner` | — | ✅ owner |
| `ar-promote` | `a:creator`, `a:hi` | KIP → KIB (canonization). Cần multi-actor quorum hoặc HI seal | ⚠️ quorum/HI required |
| `ar-transfer` | `a:owner` | ar-copyright STAYS with creator | ⚠️ copyright preserved |
| `ar-seal` | `a:owner`, `a:hi` | Seal trước promote là suboptimal nhưng valid | ⚠️ caution |
| `ar-destroy` | `a:hi.sovereign` ONLY | KIP có thể đã được referenced. Destroy chỉ khi không có in-edges + HI override | 🔴 CRITICAL — HI sovereign only |
| `ar-audit` | `a:public` | Audit trail của KIP nên public để accountability | ✅ public |

**CSA Finding KIP — CRITICAL:** `ar-destroy` phải yêu cầu `a:hi.sovereign` — không phải chỉ `a:owner`. Lý do: KIP có thể đã được nhiều particles khác reference. Destroy sẽ break dep graph. Cần HI sovereign level vì đây là knowledge IP có giá trị.

---

### 2.4 KIB — Knowledge Insight Block (Canon block)

> **Bản chất:** Sealed, canonical knowledge. Bất biến hoàn toàn.
> **Legal analogy:** Văn bản pháp lý đã được đăng ký chính thức — không thể sửa đổi.
> **Rust analogy:** `&'static T` — static lifetime, shared reference, immutable forever.

| Action | Holder mặc định | Ràng buộc | CSA Verdict |
|--------|-----------------|-----------|-------------|
| `ar-read` | `a:public` | — | ✅ public |
| `ar-read-meta` | `a:public` | — | ✅ public |
| `ar-write` | ❌ | SEALED. Rust: `&'static T` không bao giờ &mut | ❌ ABSOLUTELY NEVER |
| `ar-execute` | — | — | ❌ NEVER |
| `ar-execute-sb` | — | — | ❌ NEVER |
| `ar-refine` | ❌ | Nếu muốn improve → tạo KIP mới với parent=KIB | ❌ create new particle instead |
| `ar-extend` | ❌ | Tương tự — tạo mới, không extend KIB | ❌ |
| `ar-copyright` | `a:creator` 🔒 | — | 🔒 immutable |
| `ar-license` | `a:sys.canonical` | Owner là canonical authority post-seal | ✅ canonical auth |
| `ar-connect` | `a:public` | KIB là ontology anchor — được reference rộng rãi | ✅ public |
| `ar-teleport` | `a:public` | KIB stable → full teleport allowed | ✅ public |
| `ar-delegate` | `a:sys.canonical` | Chỉ canonical auth mới có quyền delegate từ KIB | ⚠️ canonical auth only |
| `ar-revoke` | `a:hi.sovereign` | Revoke connect/teleport trong emergency chỉ HI sovereign | ⚠️ emergency only |
| `ar-promote` | ❌ | KIB là đỉnh của lifecycle cognitive — không promote tiếp | ❌ terminal state |
| `ar-transfer` | ❌ | ar-own của KIB thuộc sys.canonical — không transfer | ❌ |
| `ar-seal` | ❌ | Đã sealed | ❌ already sealed |
| `ar-destroy` | ❌ | **Không bao giờ.** KIB là canon ontology. Destroy sẽ corrupt toàn bộ system | ❌ ABSOLUTE PROHIBITION |
| `ar-audit` | `a:public` | — | ✅ public |

**CSA Finding KIB — CRITICAL RULING:** `ar-destroy` = ABSOLUTE PROHIBITION. Phải hardcode vào ARE validator: `if particle.type == KIB: reject destroy`. Không phải chính sách (policy) mà là **invariant vật lý** trong hệ thống.

---

### 2.5 RDP — Reality Demand Particle (Yêu cầu từ thực tế)

> **Bản chất:** Input từ real-world requirements, thường từ HI. Là "đầu bài."
> **Legal analogy:** Yêu cầu đặt hàng (purchase order) — có tính ràng buộc với creator.
> **Rust analogy:** `Pin<Box<Requirement>>` — pinned, không thể di chuyển khỏi context gốc.

| Action | Holder mặc định | Ràng buộc | CSA Verdict |
|--------|-----------------|-----------|-------------|
| `ar-read` | `a:team` | RDP là internal requirement — không public | ⚠️ team scope |
| `ar-write` | `a:creator`, `a:hi` | Chỉ người đặt yêu cầu và HI có thể sửa | ⚠️ restricted |
| `ar-execute` | — | — | ❌ NEVER |
| `ar-refine` | `a:hi` | HI có thể clarify requirements | ⚠️ HI only |
| `ar-extend` | `a:hi` | Breakdown thành sub-requirements | ⚠️ HI only |
| `ar-copyright` | `a:creator` 🔒 | — | 🔒 |
| `ar-connect` | `a:team` | Team members tạo dep từ particles đáp ứng RDP | ⚠️ team |
| `ar-teleport` | `a:authorized` | — | ⚠️ |
| `ar-promote` | `a:hi` | HI validate requirement → promote sang KIP | ⚠️ HI only |
| `ar-destroy` | `a:hi.sovereign` | Requirement bị hủy chỉ khi HI sovereign xác nhận | ⚠️ HI sovereign |
| `ar-audit` | `a:team`, `a:hi` | — | ✅ |

**CSA Finding RDP:** RDP cần scope isolation chặt hơn KIP/LIP. Đây là internal business requirement — public read sẽ leak strategic intent.

---

### 2.6 RAP — Realized Artifact Particle (Bản thảo artifact)

> **Bản chất:** Work-in-progress artifact, collaborative. Pre-crystallization.
> **Legal analogy:** Bản thảo hợp đồng đang được đàm phán.
> **Rust analogy:** `RefCell<Artifact>` — interior mutability, multiple borrows managed at runtime.

| Action | Holder mặc định | Ràng buộc | CSA Verdict |
|--------|-----------------|-----------|-------------|
| `ar-read` | `a:team` | Collaborative artifact — team access | ✅ team |
| `ar-write` | `a:creator`, `a:authorized` | Cần exclusive lease khi write | ⚠️ lease required |
| `ar-execute` | — | — | ❌ NEVER |
| `ar-refine` | `a:team` | Collaborative refinement | ✅ team |
| `ar-extend` | ❌ | RAP extend → RAP mới có quan hệ composition, OK nhưng cần ar-connect thay vì extend | ⚠️ use connect instead |
| `ar-copyright` | `a:creator` 🔒 | — | 🔒 |
| `ar-connect` | `a:team` | — | ✅ team |
| `ar-teleport` | ❌ | Draft artifact — unstable, không teleport | ❌ |
| `ar-promote` | `a:creator`, `a:hi`, `a:aia.expert` | Promote RAP → CAP (crystallization). Requires deps stable | ⚠️ deps must be stable |
| `ar-transfer` | `a:owner` | — | ⚠️ |
| `ar-destroy` | `a:owner` | Nếu chưa có in-deps | ⚠️ |
| `ar-audit` | `a:team`, `a:hi` | — | ✅ |

---

### 2.7 REP — Realized Execute Particle ⚠️ HIGHEST RISK IN REALIZATION LAYER

> **Bản chất:** Bản thảo execution unit. Có khả năng chạy code thực sự.
> **Legal analogy:** Hợp đồng chưa ký nhưng có điều khoản thực thi — cực kỳ cẩn thận.
> **Rust analogy:** `unsafe { ... }` block đang trong review — chưa được audit, nhưng CÓ THỂ chạy.

| Action | Holder mặc định | Ràng buộc **bắt buộc** | CSA Verdict |
|--------|-----------------|----------------------|-------------|
| `ar-read` | `a:team` | — | ✅ team |
| `ar-write` | `a:creator`, `a:authorized` | Exclusive lease. MLB log mọi write | ⚠️ full audit |
| `ar-execute` | ❌ | **TUYỆT ĐỐI KHÔNG.** REP chưa qua crystallization. Không bao giờ execute trong production | ❌ **ABSOLUTE** |
| `ar-execute-sb` | `a:authorized` | **Sandbox ONLY.** Điều kiện bắt buộc: (1) Isolated VM/container, (2) No network, (3) No FS access, (4) Time limit ≤ 30s, (5) Resource cap, (6) Full audit log, (7) HI oversight notification | ⚠️ **7 ĐIỀU KIỆN BẮT BUỘC** |
| `ar-refine` | `a:team` | Collaborative. Attribution tracked | ✅ team |
| `ar-extend` | ❌ | — | ❌ |
| `ar-copyright` | `a:creator` 🔒 | — | 🔒 |
| `ar-connect` | `a:team` | — | ✅ team |
| `ar-teleport` | ❌ | Execution particle chưa sealed — KHÔNG teleport | ❌ |
| `ar-promote` | `a:creator`, `a:hi` | Promote REP → CEP yêu cầu: (1) HI review, (2) Security audit, (3) All 7 sandbox conditions passed | ⚠️ security review mandatory |
| `ar-destroy` | `a:owner`, `a:hi` | — | ⚠️ prefer destroy over abandonment |
| `ar-audit` | `a:team`, `a:hi`, `a:sys.auditor` | Audit trail phải public cho team — no dark execution | ✅ **mandatory** |

**CSA Finding REP — SECURITY CRITICAL:**
1. `ar-execute` (không sandbox) = **absolute prohibition**. Không có exception nào.
2. `ar-execute-sb` phải có **7 điều kiện cứng** — thiếu 1 là reject.
3. Mọi `ar-execute-sb` event phải sinh **HI notification** ngay lập tức (không async).
4. REP execution log phải được **MLB ghi lại với priority=CRITICAL**.

---

### 2.8 RFP — Realized Feature Particle (Bản thảo feature)

> **Bản chất:** Feature đang được xây dựng. An toàn hơn REP vì không directly executable.
> **Legal analogy:** Bản thiết kế kiến trúc đang vẽ — có hình dạng nhưng chưa xây.

| Action | Holder | Ràng buộc | CSA Verdict |
|--------|--------|-----------|-------------|
| `ar-read` | `a:team` | — | ✅ team |
| `ar-write` | `a:creator`, `a:authorized` | Lease required | ⚠️ |
| `ar-execute` | — | — | ❌ NEVER |
| `ar-execute-sb` | — | Feature bản thảo không có execution semantics | ❌ |
| `ar-refine` | `a:team` | — | ✅ |
| `ar-connect` | `a:team` | — | ✅ |
| `ar-teleport` | ❌ | Draft | ❌ |
| `ar-promote` | `a:creator`, `a:hi`, `a:aia.expert` | Promote RFP → CFP | ⚠️ review required |
| `ar-audit` | `a:team` | — | ✅ |

---

### 2.9 CAP — Crystallized Artifact Particle ⭐ CANONICAL

> **Bản chất:** Artifact bất biến, đã được seal. Source of truth.
> **Legal analogy:** Bằng sáng chế đã đăng ký — bảo hộ đầy đủ, không thể sửa.
> **Rust analogy:** `Arc<Box<dyn Artifact>>` — reference counted, shared, heap-allocated, immutable.

| Action | Holder | Ràng buộc | CSA Verdict |
|--------|--------|-----------|-------------|
| `ar-read` | `a:public` | Public — đây là mục tiêu của crystallization | ✅ public |
| `ar-read-meta` | `a:public` | — | ✅ public |
| `ar-write` | ❌ | **SEALED.** CRC16 + FEH validation sẽ reject | ❌ system enforced |
| `ar-execute` | — | Artifact không executable (không phải CEP) | — N/A |
| `ar-refine` | ❌ | Tạo KIP mới → promote → CAP mới. Không refine CAP | ❌ create new lineage |
| `ar-extend` | ❌ | — | ❌ |
| `ar-copyright` | `a:creator` 🔒 | Moral right preserved forever | 🔒 |
| `ar-license` | `a:sys.canonical` | Canonical auth quản lý usage licenses | ✅ |
| `ar-connect` | `a:public` | — | ✅ public |
| `ar-teleport` | `a:public` | Stable + sealed → full teleport | ✅ public |
| `ar-delegate` | `a:sys.canonical` | Giới hạn — canonical auth delegate license rights | ⚠️ scope-limited |
| `ar-revoke` | `a:hi.sovereign` | Emergency revocation của licenses | ⚠️ emergency + audit |
| `ar-promote` | — | CAP là terminal trong crystallized layer (không promote tiếp) | — N/A |
| `ar-transfer` | ❌ | ar-own gắn với sys.canonical | ❌ |
| `ar-seal` | ❌ | Already sealed | ❌ |
| `ar-destroy` | ❌ | **TUYỆT ĐỐI KHÔNG.** CAP là PLB-anchored. Hash đã ghi lên cloud ledger | ❌ ABSOLUTE |
| `ar-audit` | `a:public` | Transparency — audit trail công khai | ✅ public |

**CSA Finding CAP:** `ar-license` cần spec rõ sublicense model:
- CAP license không cho phép `ar-refine` or `ar-extend` của canonical particle
- Licensee chỉ được `ar-read` + `ar-connect` + `ar-teleport`
- Đây là **read-only license model** — ghi rõ trong `ara.ar_license.scope`

---

### 2.10 CEP — Crystallized Execute Particle 🔴 CROWN JEWEL — HIGHEST RISK

> **Bản chất:** Execution unit đã crystallized. Chạy trong ARE. Có quyền tác động thực sự lên hệ thống.
> **Legal analogy:** Hợp đồng đã công chứng với điều khoản thực thi tự động — như một "smart contract" có giá trị pháp lý.
> **Rust analogy:** `unsafe extern "C" fn()` đã được audit + sign — callable nhưng cực kỳ cẩn thận.

| Action | Holder | Ràng buộc **CỨT THÉP** | CSA Verdict |
|--------|--------|------------------------|-------------|
| `ar-read` | `a:authorized` | **Không public.** CEP internals là sensitive | ⚠️ authorized only |
| `ar-read-meta` | `a:public` | Metadata (type, name, tags) — OK | ✅ public |
| `ar-write` | ❌ | SEALED + UP-128 CRC enforced | ❌ system enforced |
| `ar-execute` | `a:authorized` | **Điều kiện cứng bắt buộc:** (1) Actor trong authorized allowlist của CEP, (2) ARE execution context validated, (3) RC.EXEC contract active, (4) Resource quota không exceeded, (5) Rate limit chưa hit, (6) Full audit log entry TRƯỚC khi execute (pre-execution commit), (7) HIP notification sinh ra, (8) Post-execution state hash verified | ⚠️ **8 GUARDS BẮT BUỘC** |
| `ar-execute-sb` | `a:aia.expert`, `a:authorized` | Dùng để test CEP trong isolated env | ⚠️ 8 guards + isolation |
| `ar-refine` | ❌ | — | ❌ |
| `ar-extend` | ❌ | — | ❌ |
| `ar-copyright` | `a:creator` 🔒 | — | 🔒 |
| `ar-license` | `a:sys.canonical` | License ar-execute cho specific actors | ✅ canonical only |
| `ar-connect` | `a:authorized` | Hạn chế — chỉ actors có legitimate dep | ⚠️ authorized |
| `ar-teleport` | `a:authorized` | Cho phép QITE projection nhưng không thay đổi execution semantics | ⚠️ audit required |
| `ar-delegate` | `a:sys.canonical` | Canonical có thể delegate ar-execute đến authorized actors | ⚠️ explicit + time-bounded |
| `ar-revoke` | `a:hi.sovereign`, `a:sys.canonical` | Revoke ar-execute từ actor nếu anomaly detected | ✅ immediate |
| `ar-destroy` | ❌ | **ABSOLUTE.** PLB-anchored. Không thể xóa | ❌ ABSOLUTE |
| `ar-audit` | `a:hi`, `a:sys.auditor`, `a:owner` | **Mandatory public audit** — mọi execute event phải auditable | ✅ **mandatory** |

**CSA Finding CEP — 5 CRITICAL RULINGS:**

**RULING 1 — Pre-execution Commit:**
Audit log entry phải được **commit vào MLB TRƯỚC** khi execute bắt đầu. Nếu execution crash → log vẫn có "attempted". Không có "fire-and-forget" execution.

**RULING 2 — Rate Limiting is ARA:**
`ar-execute` phải embed rate limit trong ARA:
```yaml
ara.ar_execute.rate_limit:
  per_actor: 100/hour (default)
  per_cep: 1000/hour (default)
  burst_limit: 10/minute
  violation: revoke_lease + HI_alert
```

**RULING 3 — No Cross-CEP Execute Chain without explicit approval:**
CEP-A không được trigger CEP-B execution nếu không có `ar-execute.chain_to: [CEP-B.pid]` explicitly trong ARA. Tránh privilege escalation through chaining.

**RULING 4 — Anomaly Detection Integration:**
RC.AUDIT phải monitor CEP execute patterns. Bất thường (actor lạ, tần suất cao, off-hours) → `emergency_freeze` ngay.

**RULING 5 — Dead CEP Policy:**
CEP không được execute trong 180 ngày → automatically mark `status: dormant`. Dormant CEP cần HI re-authorization trước khi execute lại.

---

### 2.11 CFP — Crystallized Feature Particle

> **Bản chất:** Feature callable từ surface. Public API endpoint.
> **Legal analogy:** Điều khoản dịch vụ công khai — ai cũng có thể dùng theo terms.
> **Rust analogy:** `pub fn feature() -> Result<T, E>` — public, type-safe, authenticated at boundary.

| Action | Holder | Ràng buộc | CSA Verdict |
|--------|--------|-----------|-------------|
| `ar-read` | `a:public` | Feature description/docs là public | ✅ public |
| `ar-write` | ❌ | Sealed | ❌ |
| `ar-execute` | `a:public` | Thông qua authentication layer. CFP execution = "gọi API" — nhưng phải qua surface auth | ⚠️ auth-gated |
| `ar-refine` | ❌ | — | ❌ |
| `ar-copyright` | `a:creator` 🔒 | — | 🔒 |
| `ar-license` | `a:sys.canonical` | Usage terms cho CFP | ✅ |
| `ar-connect` | `a:public` | — | ✅ |
| `ar-teleport` | `a:public` | — | ✅ |
| `ar-destroy` | ❌ | PLB-anchored | ❌ ABSOLUTE |
| `ar-audit` | `a:public` | Usage statistics (không phải security log) | ✅ |

**CSA Finding CFP:** `ar-execute` = "public" nhưng phải đi qua **surface authentication** — không phải directly. CFP là `.wasm` module. Surface layer (SEP) act as gateway. Nếu bypass surface → phải có explicit `ar-execute.direct` permission.

---

### 2.12 Surface Particles (SAP, SEP, SFP, SDP)

> **Bản chất:** Projection-only. Auto-generated từ crystallized particles. Không có independent identity.
> **Legal analogy:** Catalogue/brochure — hình ảnh của sản phẩm, không phải sản phẩm.
> **Rust analogy:** `Display` trait — chỉ hiển thị, không thay đổi underlying data.

| Action | SAP | SEP | SFP | SDP | Lý do |
|--------|-----|-----|-----|-----|-------|
| `ar-read` | ✅ public | ✅ public | ✅ public | ✅ public | Projection được tạo ra để đọc |
| `ar-write` | ❌ | ❌ | ❌ | ❌ | Auto-generated. Write vào source (CAP/CEP/CFP) |
| `ar-execute` | ❌ | ❌ | ❌ | ❌ | Execute qua CEP/CFP, không phải surface projection |
| `ar-refine` | ❌ | ❌ | ❌ | ❌ | — |
| `ar-connect` | ❌ | ❌ | ❌ | ❌ | Connect vào source particle, không vào projection |
| `ar-teleport` | ❌ | ❌ | ❌ | ❌ | Surface IS the projected view — teleporting again = nonsense |
| `ar-destroy` | ❌ | ❌ | ❌ | ❌ | System-managed lifecycle |
| `ar-audit` | ✅ | ✅ | ✅ | ✅ | View statistics |

**CSA Finding Surface:** Surface particles nên là **generated artifacts** — không nên có independent ARA records. ARA của surface particle là **pointer to source's ARA**. Tiết kiệm storage, đảm bảo consistency.

---

### 2.13 HIP — Hyper Information Particle (Lineage + Meta overlay)

> **Bản chất:** Chứa audit trail, lineage graph, meta-information về particles khác. Sensitive.
> **Legal analogy:** Hồ sơ pháp lý (legal file) — chứa lịch sử, không phải nội dung.
> **Rust analogy:** `std::backtrace::Backtrace` — diagnostic info, restricted access.

| Action | Holder | Ràng buộc | CSA Verdict |
|--------|--------|-----------|-------------|
| `ar-read` | `a:authorized`, `a:hi`, `a:sys.auditor` | HIP chứa sensitive audit trail — **KHÔNG PUBLIC** | ⚠️ restricted |
| `ar-read-meta` | `a:public` | Type/existence OK, không phải content | ✅ |
| `ar-write` | `a:sys.auditor` ONLY | HIP là append-only. Chỉ audit system được write | ⚠️ append-only |
| `ar-execute` | — | — | ❌ |
| `ar-connect` | ❌ | HIP không là target của dep edges | ❌ |
| `ar-teleport` | ❌ | HIP không teleport | ❌ |
| `ar-destroy` | ❌ | HIP là permanent audit record | ❌ ABSOLUTE |
| `ar-audit` | `a:hi.sovereign` | Audit of the audit — chỉ HI sovereign | ✅ sovereign only |

**CSA Finding HIP — CRITICAL:** HIP `ar-read` = **KHÔNG PUBLIC** là ruling quan trọng. HIP chứa: actor identities, timestamps, execution patterns, ARA change history. Nếu public → information leak cho adversarial actor biết cách exploit hệ thống.

---

## III. RISK MATRIX TỔNG HỢP

```
                        SEVERITY OF IMPACT
                  LOW          MED         HIGH       CRITICAL
                 ─────────────────────────────────────────────
LIKELIHOOD  HIGH │ ar-read   │ ar-refine  │ar-write  │  [none] │
                 │ ar-connect│ ar-extend  │ar-promote│         │
           MED   │ar-teleport│ ar-license │ar-execute│ar-seal  │
                 │ ar-audit  │ ar-delegate│   -sb    │         │
           LOW   │ar-read-   │ ar-revoke  │ar-transfer│ar-execute│
                 │  meta     │            │          │(CEP,no SB)│
          NEVER  │           │            │ar-destroy│ar-write  │
                 │           │            │(canonical)│(sealed)  │
                 ─────────────────────────────────────────────
```

**DANGER ZONES được xác định:**

| Zone | Actions | Biện pháp |
|------|---------|-----------|
| 🔴 **RED ZONE** | `ar-execute` (CEP, production) | 8-guard mandatory |
| 🔴 **RED ZONE** | `ar-destroy` (KIB, CAP, CEP, CFP) | Absolute prohibition + system enforced |
| 🔴 **RED ZONE** | `ar-execute` (REP, no sandbox) | Absolute prohibition |
| 🟠 **ORANGE ZONE** | `ar-execute-sb` (REP, CEP) | 7-guard + HI notification |
| 🟠 **ORANGE ZONE** | `ar-seal` (any particle) | Irreversibility warning + confirmation |
| 🟠 **ORANGE ZONE** | `ar-transfer` (ownership) | MLB logged + HI notified |
| 🟠 **ORANGE ZONE** | `ar-read` (HIP content) | Strict authorization required |

---

## IV. FORMAL CSA RULINGS

### RULING-001 — ar-copyright là Moral Right bất khả nhượng

```
RULING: ar-copyright CANNOT be transferred via ar-transfer.
        Creator's moral right persists regardless of ownership changes.

IMPLEMENTATION:
  - UP-128 header stores BOTH creator.pid AND owner.pid separately
  - creator field: IMMUTABLE after creation
  - owner field: mutable via ar-transfer
  - ar-copyright.holder = always creator, never changes
```

### RULING-002 — ar-destroy Prohibition Matrix

```
RULING: ar-destroy is PROHIBITED (system-enforced) for:
  - KIB: terminal cognitive particle, ontology anchor
  - CAP, CEP, CFP: PLB-anchored, hash on cloud ledger
  - HIP: permanent audit record
  
ENFORCEMENT: ARE validator + APE Compiler MUST reject at binary level.
Not a policy, an INVARIANT.

For particles where ar-destroy IS allowed (RIP, LIP, KIP, RDP, RAP, REP, RFP):
  Pre-condition: in-degree(particle) == 0 in KGI
  → Cannot destroy if anything depends on it
```

### RULING-003 — CEP ar-execute 8-Guard Protocol

```
RULING: ar-execute on CEP requires ALL 8 guards simultaneously:

Guard 1: actor in CEP.ara.ar_execute.allowlist
Guard 2: ARE execution context validated by RCME
Guard 3: RC.EXEC contract active (not expired/paused)
Guard 4: actor's resource quota not exceeded
Guard 5: rate limit not exceeded (per-actor AND per-CEP)
Guard 6: Pre-execution audit log entry committed to MLB
Guard 7: HIP notification generated (async OK)
Guard 8: RC.AUTH validates authority ceiling

IF any guard fails → REJECT. Log rejection with guard_id.
NO exceptions. NO bypass mechanism.
```

### RULING-004 — ar-delegate Depth Limit

```
RULING: ar-delegate chains are limited to depth=1 by default.

Actor A (owner) → delegates to Actor B [depth=1]
Actor B CANNOT → delegate to Actor C [depth would be 2, BLOCKED]

Exception: depth=2 allowed ONLY with explicit hi.sovereign approval
           + time-bounded (max 30 days)
           + logged to MLB with chain trace

Rationale: Prevents right diffusion beyond visibility horizon.
           Rust analogy: re-borrowing &mut T already borrowed is UB.
```

### RULING-005 — ar-teleport Blocking During Exclusive Write

```
RULING: ar-teleport MUST be blocked when ar-write exclusive lease is active.

Rationale: Teleporting a particle being mutated projects stale/partial state.
           Rust analogy: cannot Send &mut T without Sync guarantee.

IMPLEMENTATION: ara_perm_mask.TELEPORT_OPEN bit auto-clears
                when ar_operate[exclusive=true] is activated.
                Restored when exclusive lease expires/revoked.
```

### RULING-006 — ar-read HIP Restricted

```
RULING: HIP.ar-read is NOT public.

Access requires:
  - a:hi (any human), OR
  - a:sys.auditor, OR  
  - explicit ar-read grant from HI

Rationale: HIP contains actor patterns, timing data, ARA mutation history.
           This is operational intelligence data — must not be leakable.
```

### RULING-007 — Surface Particle ARA Delegation

```
RULING: Surface particles (SAP/SEP/SFP/SDP) do NOT have independent ARA.
        Their ARA = pointer to source particle's ARA.

IMPLEMENTATION: UFP.ara field = ARARef (pointer) for surface types
                Surface ARA is derived, not stored separately.
                Saves storage + guarantees consistency with source.
```

---

## V. CSA EXECUTIVE SUMMARY

### Chấp thuận có điều kiện

| Category | Verdict | Điều kiện |
|----------|---------|-----------|
| RIP, LIP, KDP | ✅ **Approved** | Implement ar-teleport block |
| KIP, KIB | ✅ **Approved** | KIP ar-destroy → HI sovereign only; KIB ar-destroy → ABSOLUTE BLOCK |
| RAP, RFP | ✅ **Approved** | — |
| REP | ⚠️ **Conditional** | 7-guard sandbox + HI notification MANDATORY |
| CAP, CFP | ✅ **Approved** | Surface ARA delegation model |
| CEP | ⚠️ **Conditional** | 8-guard protocol MANDATORY. Dead CEP policy MANDATORY |
| Surface | ✅ **Approved** | ARA pointer model (RULING-007) |
| HIP | ⚠️ **Conditional** | RULING-006 restricted read MANDATORY |

### 5 Khuyến nghị Triển khai

**[P0 — Critical]** Implement 8-guard CEP execute protocol trước khi production. Không deploy CEP execution engine nếu thiếu bất kỳ guard nào.

**[P0 — Critical]** Hardcode ar-destroy prohibition vào ARE validator cho `{KIB, CAP, CEP, CFP, HIP}` ở binary level — không phải policy file.

**[P1 — High]** Implement `creator` field riêng biệt với `owner` field trong UP-128 header (hoặc AIL metadata) để preserve moral rights sau ownership transfer.

**[P1 — High]** HIP read restriction (RULING-006) phải được enforce ở QITE layer — không phải application layer. QITE filter trước khi return results.

**[P2 — Medium]** Group-based ARA: Bổ sung `a:group:<id>` actor type để manage permissions theo nhóm (e.g., `a:group:qite-devs`) thay vì cấp từng actor. Quarterly review required.

---

*CSA Audit signed. Implement before first CEP deployment.*
