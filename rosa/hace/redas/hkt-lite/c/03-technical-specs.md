# HKT-Lite — Technical Specs
> Artifact: `03-technical-specs.md` | Layer: Spec | Status: CANONICAL_DRAFT

---

## 3.1 HKT Record & Prefix Canon

### HKT Record
Đơn vị tri thức cơ bản trong HKT-Lite, được lưu dưới dạng file `.ail`.

**Định danh:**
```
record_id = SHA256(content)   # content-addressed hash
```

**Cấu trúc:**
```
<record_id>-<prefix>-<slug>.ail
```

**Quy tắc quan trọng:**
> Prefix trong tên file là **semantic intent tag** (mục đích ngữ nghĩa), **không** quyết định ontological state.
> State được quyết định bởi **vị trí** trong `x/` (contribution) hay `canon/` (authority).

### Prefix Canon

| Prefix | Semantic Intent | Default Particle | Crystal Target |
|--------|----------------|------------------|----------------|
| `cnn-` | Canon declaration | KIB | CAP |
| `spc-` | Specification | KIP | CAP |
| `ptc-` | Protocol | KIP | CAP |
| `bpt-` | Blueprint | KIP | CAP |
| `stg-` | Strategy | KIP | CAP |
| `ist-` | Insight | KIP | KIB |
| `cpt-` | Concept | KIP | KIB |
| `def-` | Definition | KIP | KIB |
| `term-` | Glossary term | KIP | KIB |
| `rule-` | Rule | KIP | CAP |
| `ply-` | Policy | KIP | CAP |
| `sol-` | Solution | KIP | CAP |
| `arch-` | Architecture | KIP | CAP |
| `pat-` | Pattern | KIP | KIB |
| `drt-` | Draft | LIP | — |
| `sug-` | Suggestion | LIP | — |
| `upt-` | Update | LIP | — |
| `aft-` | Artifact | RAP | CAP |
| `code-` | Code | REP | CEP |
| `feat-` | Feature | RFP | CFP |

---

## 3.2 Knowledge Graph Index (KGI)

### Định nghĩa
KGI là **chỉ mục DAG** (Directed Acyclic Graph) cho toàn bộ HKT Records.

```
Node: HKT Record (particle)
Edge: semantic relationship
```

### Edge Types (Quan hệ)

| Edge | Mô tả |
|------|-------|
| `refines` | A làm rõ/cải thiện B |
| `depends_on` | A phụ thuộc vào B |
| `crystallizes_to` | A (LIP/RAP) → B (CAP/CEP) |
| `supersedes` | A thay thế B |
| `derives_from` | A được sinh ra từ B |
| `conflicts_with` | A mâu thuẫn với B (cần resolve) |

### Chức năng KGI
1. **Lineage tracing** — truy vết nguồn gốc của mọi artifact
2. **Crystallization candidate detection** — tìm particle đủ điều kiện kết tinh
3. **Cycle detection** — phát hiện vòng lặp phụ thuộc
4. **Impact analysis** — đánh giá ảnh hưởng khi một particle thay đổi

---

## 3.3 QITE — Query Index Teleport Engine

### Tổng quan
**QITE** ("Hace Qite") là macro engine xử lý mọi truy vấn trên HKT.

```yaml
codename: "Hace Qite"
type: macro_engine
interface: QDSL (Query Domain Specific Language)
```

### Semantic Projection ("Teleport")
Cơ chế cốt lõi của QITE: **thay đổi góc nhìn ngữ nghĩa** mà không di chuyển tài nguyên vật lý (RRP).

```
Query "view X as Y-perspective"
  → QITE projects X through Y's semantic lens
  → Returns: Y-contextualized view of X
  → X's physical location: unchanged
```

### Resolution Priority
```
block → canon → release → x/ (contribution)
```
QITE luôn trả về phiên bản **ổn định nhất** của một artifact.

### Cost Model (Query Optimizer)
```yaml
cost_factors:
  tag_selectivity:    weight: 0.4   # độ chọn lọc của tag
  governance_priority: weight: 0.35  # ưu tiên governance layer
  index_depth:        weight: 0.25  # độ sâu trong index tree

tag_index_order: governance → layer → root → sub
```

### QDSL Query Ví dụ
```
QITE: FIND particle WHERE tags CONTAINS "t:infra.sdme"
      AND state = "canonical"
      TELEPORT perspective "runtime.ARE"

QITE: RESOLVE "hkt://kip/canon/spc-sdme-v2.ail"
      LINEAGE depth=3
```

---

## 3.4 UP-128 — Unified Particle Binary Header

### Mục đích
Mọi **crystallized particle** (CAP, CEP, CFP) khi được compile bởi APE Compiler phải có header **128 byte** thống nhất ở đầu file.

Header đảm bảo ARE loader có thể **xác thực và nạp particle** mà không cần hiểu định dạng phần mở rộng.

### Header Structure (128 bytes)

```c
typedef struct UP128_Header {
    uint8_t  magic[4];               // 0x48 0x4B 0x54 0x00 ("HKT\0")
    uint8_t  version;                // Header version
    uint8_t  particle_type;          // CAP=1, CEP=2, CFP=3
    uint8_t  flags;                  // reserved
    uint8_t  _pad1;
    uint8_t  particle_id[32];        // SHA256 of canonical content
    uint8_t  crystallization_hash[32]; // SHA256 at crystallization time
    uint8_t  authority_mask_hash[16]; // MD5 of authority mask
    uint32_t dependency_count;       // number of declared dependencies
    uint32_t payload_offset;         // byte offset to actual payload
    uint32_t payload_size;           // size of payload in bytes
    uint64_t crystallized_at;        // Unix timestamp (ms)
    uint8_t  _reserved[11];          // padding to 128 bytes
} UP128_Header;
```

### Supported Extensions
```
.ae   — Artifact Execution (CAP, CEP)
.ape  — APE compiled output (CAP)
.wasm — WebAssembly (CFP)
```

---

## 3.5 AIL — Artifact Interchange Language

### Mục đích
Định dạng file cho mọi HKT Record ở tầng **Cognitive** và **Realization** (`.ail`).

AIL là file text với cấu trúc:
```
[YAML front-matter header]
---
[Markdown content body]
```

### Header Schema

```yaml
# AIL Front-matter Schema
id: "kip/x/t3c/trae/spc-sdme-v1"      # canonical path ID
record_id: "<sha256-hash>"              # content hash (auto-generated)
intent: "SPECIFY_STORAGE_ENGINE"        # semantic intent
prefix: "spc-"                          # prefix tag
particle_type: "KIP"                    # ontological class
status: "candidate"                     # draft | candidate | crystallized | canon
actor: "t3c.trae"                       # contributing actor
created_at: "2025-01-01T00:00:00Z"
updated_at: "2025-01-01T00:00:00Z"
tags:
  - "t:infra.storage"                   # topic tag
  - "d:runtime"                         # domain tag
  - "e:engine.sdme"                     # entity tag
dependencies: []                        # list of record_ids
seals: []                               # HI/AIA seal records
```

### Content Body
Phần nội dung viết bằng **Markdown**, không có cấu trúc bắt buộc. Nội dung là nguồn để:
- Prefix auto-detection (Vibe Extractor)
- Topic ontology injection
- Dependency extraction (PDE)
