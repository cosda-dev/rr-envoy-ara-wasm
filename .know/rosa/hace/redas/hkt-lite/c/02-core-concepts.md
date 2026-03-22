# HKT-Lite — Core Concepts
> Artifact: `02-core-concepts.md` | Layer: Foundation | Status: CANONICAL_DRAFT

---

## 2.1 Rule Contract (RC) — Hợp đồng Thẩm quyền

RC là **xương sống quản trị** của toàn hệ thống. Một RC định nghĩa tập các luật:
- **Bất biến** — không thể thay đổi sau khi sealed
- **Có thẩm quyền** — được ký bởi HI hoặc quorum
- **Deterministic** — có thể thực thi xác định

### RC là cây phân nhánh fractal

```
RC Root (meta axioms)
├── RC.EXEC (EC)     — Execution Contract
├── RC.GOV           — Governance
├── RC.ECON          — Economy & Audit
├── RC.AUTH          — Authority & Role Binding
├── RC.RUNTIME       — Runtime & State Invariants
├── RC.DATA          — Data Integrity
├── RC.NET           — Network & Consensus
├── RC.HARD          — Hardware Attestation
├── RC.VERSION       — Versioning & Migration
└── RC.AUDIT         — Replay & Anomaly Detection
```

### RC Root — Axioms
Định nghĩa các thuộc tính nền cho mọi RC:
- Tính xác định (determinism)
- Seal requirement
- Phạm vi thẩm quyền (authority scope)
- Fork conditions

### RC.EXEC — Execution Contract (EC)
Nhánh RC chịu trách nhiệm:
- Xác thực quá trình build deterministic
- Điều phối Distributed EC (quorum-based)
- Quản lý Nested EC (EC lồng nhau)

---

## 2.2 Hệ thống Particle

Toàn bộ thực thể tri thức trong HKT được biểu diễn như **particle** — đơn vị ontology tối thiểu.

### Nhóm Cognitive (Nhận thức)

| Particle | Full Name | Mô tả |
|----------|-----------|-------|
| `RIP` | Raw Idea Particle | Ý tưởng thô, chưa xử lý |
| `RDP` | Reality Demand Particle | Yêu cầu từ thực tế |
| `LIP` | Logic Intent Particle | Đề xuất logic, bản thảo |
| `KIP` | Knowledge Insight Particle | Insight đã đúc kết |
| `KIB` | Knowledge Insight Block | Khối canon đã được sealed |

### Nhóm Realization (Hiện thực hóa)

| Particle | Full Name | Mô tả |
|----------|-----------|-------|
| `RAP` | Realized Artifact Particle | Bản thảo artifact |
| `REP` | Realized Execute Particle | Bản thảo execution unit |
| `RFP` | Realized Feature Particle | Bản thảo feature |

### Nhóm Crystallized (Kết tinh — bất biến)

| Particle | Full Name | Compile Target | Mô tả |
|----------|-----------|----------------|-------|
| `CAP` | Cryst Artifact Particle | `.ae` / `.ape` | Artifact bất biến |
| `CEP` | Cryst Execute Particle | `.ae` | Đơn vị thực thi deterministic |
| `CFP` | Cryst Feature Particle | `.wasm` | Feature đã đóng gói |

### Nhóm Surface (Bề mặt)

| Particle | Full Name | Mô tả |
|----------|-----------|-------|
| `SAP` | Surface Artifact Particle | Projection của CAP lên UI |
| `SEP` | Surface Execute Particle | Projection của CEP |
| `SFP` | Surface Feature Particle | Projection của CFP |
| `SDP` | Surface Decoration Particle | UI/UX decoration layer |
| `HIP` | Hyper Information Particle | Meta-data & lineage overlay |

### Lifecycle của một Particle

```
[RIP/LIP] → draft → review → candidate → crystallized → canon → block
  x/ lane                                  canon/ lane    block/ lane
  (SRBE)                                   (FRBE)         (PLB)
```

---

## 2.3 Dual-Lane Architecture (Kiến trúc Hai làn)

Mỗi particle class tồn tại ở **hai không gian song song**, phân tách sáng tạo khỏi thẩm quyền.

### Contribution Lane — `x/`

```yaml
path_pattern: "<particle_class>/x/<actor_id>/"
prefixes_allowed: [sug-, drt-, upt-, any]
sealed: false
mutable: true
authority_bound: false
storage: SRBE (sandbase)
```

**Tính chất:**
- Sandbox tự do cho HI và AIA
- Không có seal, không ràng buộc thẩm quyền
- Có thể thay đổi, experiment, propose

**Ví dụ paths:**
```
kip/x/t3c/trae/sug-sdme-spec.ail
lip/x/cursor/drt-qite-optimizer.ail
rip/x/hi/brainstorm-arch.ail
```

### Authority Lane — `release/` · `canon/` · `block/`

```yaml
release/:
  mutable: true (via versioning)
  sealed: false
  purpose: stable release, versioned artifacts

canon/:
  mutable: false
  sealed: true (HI seal or quorum)
  storage: FRBE (C-block)
  purpose: immutable canonical knowledge

block/:
  mutable: false
  sealed: true
  hash_locked: true
  storage: PLB (cloud ledger)
  purpose: fossilized, audit-ready record
```

**Resolution Priority** (QITE sử dụng):
```
block → canon → release → contribution (x/)
```

---

## 2.4 Think Throad & Parallel Civilization

### Think Throad
Một **luồng tư duy có chủ đích** — chuỗi HKT Records liên tiếp với:
- **Invariant context** ổn định: tập các giả định và authority mask không đổi trong suốt luồng
- Semantic coherence: các particle trong cùng Throad có cùng topic/domain orientation
- Linear progression: RIP → LIP → KIP → KIB

### Knowledge Fork
Xảy ra khi **invariant context phân kỳ không thể dung hòa**:

```
Điều kiện fork:
- Thay đổi giả định nền tảng (foundation axioms)
- Xung đột authority mask không thể resolve
- Topic divergence vượt threshold

Kết quả:
- Think Branch mới được tạo ra
- Branch inherit parent state tại thời điểm fork
- Branch có RC riêng từ điểm đó
```

### Parallel Civilization
Tập hợp các Think Throad có chung:
- **RC riêng** (governance riêng)
- **Authority mask riêng**
- **Không chia sẻ** crystallized authority với civilization khác

Các civilization có thể có **RAC bridges** để exchange surface artifacts, nhưng không share canon authority.

```
Civilization A ──[RAC bridge]── Civilization B
   RC.A                              RC.B
   canon/A/                          canon/B/
   (isolated authority)              (isolated authority)
```
