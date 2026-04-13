# CSA INFRA KNOWLEDGE INDEX
## `.know/infra/csa/` — Kiến trúc tổng thể từ góc nhìn CSA

```yaml
header:
  id: RC://csa.infra.knowledge.index.v1
  intent: DECLARE_SCHEMA
  status: DRAFT
  locale: vi-85

metadata:
  fractal_name: "csa.infra.knowledge.index"
  lazy_type: "knowledge_index"
  version: "1.0.0"
  era: "5-CAFE"
  created: "2025-03-04"
  author: "CSA"
```

---

## 📂 FOLDER STRUCTURE

```
.know/infra/csa/
├── 00-index.md              # File này — Index tổng
├── 01-layer-map.yaml        # Toàn bộ layer architecture (machine-readable)
├── 02-domain-registry.yaml  # Domain registry + trạng thái từng module
├── 03-critical-path.md      # Critical path P0→P3 + blockers
├── 04-integration-matrix.md # Ma trận tích hợp giữa các subsystem
└── 05-health-scorecard.yaml # Điểm sức khỏe kiến trúc theo domain
```

---

## 🎯 TÓM TẮT KIẾN TRÚC

ROS Infrastructure = **Constitutional OS** cho không gian số hóa có chủ quyền.

### 3 Lớp Chủ quyền

| Lớp | Tên | Vị trí | Vai trò |
|-----|-----|--------|---------|
| L1 | Cloud Mirror | HO (Helio) | Canon storage, read-only, no authority |
| L2 | Cognitive Layer | TI Space | AI-assisted LIP/KIP/NEP (60% AI) |
| L3 | Enforcement Layer | HA (Local) | Sealing, crystallization, judgment (100% local) |

### 8 Không gian

```
HO → Canon repository (eternal storage)
HA → Local sovereign execution (edge devices)
GO → Governance + legal overlay
CO → Transport + teleportation
TI → AI assembly reactor
PI → Physical/IoT integration
EG → Energy + resource tracking
AO → Alliance federation (multi-AO consensus)
```

### Vertical Trust Spine

```
AID → ACM → SRM → DAGE → Loader Verify → Seal Produce
```

---

## 📐 PHÂN TẦNG KỸ THUẬT

```
Tầng hiến pháp   : constitution/ (P0-P3 CLO)
Tầng động cơ     : engine/ (17 Mother + 51 Macro engines)
Tầng giao thức   : protocol/ (Trust, Bootstrap, AMO)
Tầng quy tắc     : rule/ (IPO, Determinism, Security)
Tầng đặc tả      : spec/ (VM, Loader, DNA)
Tầng thực thi    : infra/core/ (NKC, DAGE, rc-core)
Tầng tinh chỉnh  : infra/refine/ (HASI, hacetime, hace_to)
Tầng cầu nối     : infra/bridge/ (Dart, Python, Go)
Tầng Rosa        : rosa/ (Sovereignty Architecture)
```

---

## ⚡ CRITICAL MISSING (Phải có trước T3C Enable)

```yaml
P0_MISSING:
  - constitution/override-precedence-law.clo   # Law of Laws
  - constitution/authority-boundary-law.clo    # AS/TI/PI boundary
  - constitution/seal-integrity-law.clo        # Hash anchoring

P1_MISSING:
  - protocol/amo-loader-protocol.clo           # AMO bootstrap
  - protocol/registry-freeze-protocol.clo      # T3C gate control
  - rule/deterministic-build-rule.clo          # Build determinism
  - rc-core Phase 2:                           # Big-4 macros
    - "#[seal] macro"
    - "#[reality_entity] macro"
    - "#[enforce] macro"
```

---

## 🔗 NGUỒN DỮ LIỆU

```yaml
sources:
  comet: "T:/comet/ros-infra/ (ARCHITECTURE.md, FOLDER-MAP.md, structure.yaml)"
  aa_infra: "T:/aa/infra/ (core/, refine/, engine/, dna/)"
  know_v2: "T:/hace/.know/v2/infra/ (00..15 infra specs)"
  know_ros: "T:/hace/.know/v2/ros/ (ROS-INFRA-V2-COMPLETE.md)"
  rosa: "T:/hace/.know/rosa/rosa/ (rosa_overview, rose_architecture)"
  sug: "T:/hace/.know/v2/sug/ (ros-arch-scan-extended.md)"
```

---

*CSA — không vượt quyền HI | Draft awaiting review*
