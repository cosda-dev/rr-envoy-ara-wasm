# HKT-Lite — Modules & Hooks
> Artifact: `07-modules-hooks.md` | Layer: Integration | Status: CANONICAL_DRAFT

---

## Tổng quan Integration Points

```
┌─────────────────────────────────────────────────────┐
│                HKT-Lite Core                        │
│                                                     │
│  ┌──────────┐   ┌──────────┐   ┌─────────────────┐ │
│  │  QITE    │   │  RCME v2 │   │  FTS5 Overlay   │ │
│  │ Optimizer│   │  Hooks   │   │  Virtual Table  │ │
│  └────┬─────┘   └────┬─────┘   └────────┬────────┘ │
│       │              │                   │          │
│  ┌────▼─────────────▼───────────────────▼────────┐ │
│  │          SDME (state.mmdb)                     │ │
│  └────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────┘
```

---

## 6.1 QITE Query Optimizer Spec

### Cost Model

```yaml
cost_model:
  tag_selectivity:
    description: "Độ chọn lọc của tag — tag càng rare, cost càng thấp"
    weight: 0.40
    formula: "1 / frequency(tag) × coverage_factor"

  governance_priority_weight:
    description: "Block > Canon > Release > Contribution"
    weight: 0.35
    values:
      block: 1.0
      canon: 0.8
      release: 0.5
      contribution: 0.2

  index_depth:
    description: "Depth trong tag index tree"
    weight: 0.25
    note: "Deeper = more specific = lower cost for precise queries"
```

### Tag Index Tree Structure

```
Tag Index Organization:
governance → layer → root → sub

Ví dụ:
governance.can   (canon layer)
  └── layer.cryst  (crystallized)
        └── t:infra  (root domain)
              └── t:infra.storage  (sub-domain)
                    └── e:engine.sdme  (specific entity)

Query optimization:
→ Index traversal từ most-selective đến least-selective
→ Prune branches early khi governance filter applied
```

### QDSL Syntax (Query Domain Specific Language)

```
# Basic particle lookup
FIND particle WHERE id = "kip/canon/spc-sdme-v1"

# Tag-based search
FIND particles WHERE tags MATCH "t:infra.storage"
  AND status = "canonical"
  LIMIT 10

# Semantic teleport
RESOLVE "hkt://kip/x/trae/spc-sdme-v1.ail"
  TELEPORT perspective "runtime.ARE"
  DEPTH 2

# Dependency graph query
GRAPH descendants OF "kip/canon/spc-sdme-v1"
  RELATION [depends_on, crystallizes_to]
  MAX_DEPTH 3

# Cross-lane comparison
DIFF canon/"spc-sdme-v2" vs x/trae/"upt-sdme-v3"
  SHOW [added, removed, modified]
```

### Caching Strategy

```yaml
cache_layers:
  L1_hot:
    target: block + canon particles
    ttl: indefinite (immutable)
    storage: in-memory

  L2_warm:
    target: release particles
    ttl: version-based invalidation
    storage: local disk

  L3_cold:
    target: x/ contribution particles
    ttl: none (always re-fetch)
    note: "contribution particles có thể thay đổi bất kỳ lúc nào"
```

---

## 6.2 RCME — Rule Contract Macro Engine v2 Hooks

### Tổng quan
RCME v2 mở rộng từ single-branch RC sang **multi-branch RC** với cross-branch awareness.

### New Capabilities in v2

**1. Cross-Branch Dependency Resolution**
```
Problem: RC.EXEC depends on RC.AUTH policy
RCME v2:
  → Detect cross-branch dependency at load time
  → Resolve via inter-branch protocol
  → Cache resolved dependency graph
```

**2. Authority Ceiling Enforcement**
```
Problem: RC.EXEC actor tries to exceed RC.AUTH ceiling
RCME v2:
  → Each branch has authority_ceiling
  → RCME enforces ceiling at execution time
  → Violation → immediate halt + log
```

**3. Cycle Detection in RC Graph**
```
Problem: RC.A depends RC.B depends RC.A
RCME v2:
  → Topological sort of RC dependency graph
  → Detect cycles before any execution
  → Report cycle path with diagnostic info
```

**4. Composite RC Execution**
```
Use case: Execute combining RC.EXEC + RC.AUTH + RC.AUDIT
RCME v2:
  → Compose multiple RCs into unified execution context
  → Resolve conflicts between branch policies
  → Execute with combined authority mask
```

### Hook Points

```yaml
hooks:
  pre_execution:
    - validate_authority_ceiling
    - check_cross_branch_deps
    - verify_rc_seals

  on_branch_load:
    - cycle_detection
    - dependency_graph_build
    - cache_warm

  on_conflict:
    - log_conflict
    - trigger_hi_notification
    - apply_fallback_policy

  post_execution:
    - audit_trail_write
    - state_hash_verify
    - metric_emit
```

---

## 6.3 FTS5 Virtual Overlay

### Mục đích
Tích hợp **Full-Text Search** (SQLite FTS5) với `state.mmdb` thông qua SQLite Virtual Table.

### Kiến trúc

```
FTS5 Virtual Table (contentless external content)
  │
  │ rowid → entity_id mapping
  ▼
sdme_vtab (custom SQLite Virtual Table)
  │
  │ zero-copy read
  ▼
state.mmdb (memory-mapped)
```

### Tại sao "contentless external content"?

```
Thông thường: FTS5 lưu cả content + index → tốn storage gấp đôi
→ KHÔNG chấp nhận trong HKT (state.mmdb là single source of truth)

Giải pháp: FTS5 contentless mode
→ FTS5 CHỈ lưu inverted index (tokens → rowids)
→ Không lưu content
→ Khi có hit: dùng rowid để fetch content từ state.mmdb qua sdme_vtab
```

### rowid Mapping

```python
# rowid được hash từ entity_id để đảm bảo determinism
rowid = hash_to_int64(entity_id)  # consistent hash
# rowid stable across restarts
# FTS5 lookup → rowid → state.mmdb direct access
```

### Đặc tính

```yaml
properties:
  zero_copy: true       # không copy content ra FTS5
  deterministic: true   # rowid hash là deterministic
  source_of_truth: state.mmdb  # FTS5 là projection
  rebuild_trigger: on_sdme_mutation  # rebuild index on state change
  tokenizer: unicode61  # SQLite built-in, supports Vietnamese
```

### Query Example

```sql
-- Full-text search trong HKT-Lite
SELECT e.entity_id, e.particle_type, e.tags, e.content
FROM sdme_entities e
JOIN (
  SELECT rowid, rank
  FROM fts5_hkt
  WHERE fts5_hkt MATCH 'SDME storage deterministic'
  ORDER BY rank
  LIMIT 20
) fts ON fts.rowid = e.rowid_hash
WHERE e.status IN ('canonical', 'crystallized')
ORDER BY fts.rank;
```

### Sync Policy

```
FTS5 Index ← rebuild trigger ← SDME mutation event
                                       │
                     MLB logs mutation → SDME applies → trigger FTS5 rebuild
```

> FTS5 index là **eventual consistent projection** của SDME. Không bao giờ là source of truth.
