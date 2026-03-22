# HKT-Lite — Storage & Ledger Layer
> Artifact: `04-storage-ledger.md` | Layer: Infra | Status: CANONICAL_DRAFT

---

## Tổng quan

Storage layer trong HKT-Lite được phân tách thành:

```
┌──────────────────────────────────────────────────────┐
│                  On-Device Storage                   │
│  ┌──────────────┐  ┌──────────────┐                 │
│  │     FRBE     │  │     SRBE     │                 │
│  │ (immutable)  │  │  (flexible)  │                 │
│  │  C-block     │  │  x/ lane     │                 │
│  └──────────────┘  └──────────────┘                 │
│  ┌───────────────────────────────────┐              │
│  │   SDME + state.mmdb (authoritative)│              │
│  └───────────────────────────────────┘              │
│  ┌───────────────────────────────────┐              │
│  │   MLB — Memory Ledger Book (log)  │              │
│  └───────────────────────────────────┘              │
└──────────────────────────────────────────────────────┘
                       │ RAC sync
                       ▼
┌──────────────────────────────────────────────────────┐
│                    Cloud Storage                     │
│  ┌───────────────────────────────────────────────┐  │
│  │   PLB — Poly Ledger Block (immutable cloud)   │  │
│  │   C-block anchors + validated artifacts       │  │
│  └───────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────┘
```

---

## 4.1 SDME — Storage Data Memory Engine

### Vai trò
SDME là engine chịu trách nhiệm duy trì **trạng thái authoritative** của mỗi shard.

### Lưu trữ
```
state.mmdb  — memory-mapped database (MMDB format)
```

**Đặc tính:**
- **Zero-copy access** — đọc trực tiếp từ memory map
- **Single source of truth** cho state của một shard
- Quản lý **version vector** để detect conflicts

### State Model
```yaml
shard_state:
  shard_id: "<uuid>"
  version_vector: { "actor_A": 42, "actor_B": 17 }
  entities: {}           # entity_id → entity_record
  artifact_index: {}     # artifact_id → metadata
  tag_index: {}          # tag → [artifact_ids]
```

### Integration Points
- **FTS5 Virtual Overlay** truy xuất qua `sdme_vtab` (xem module 07)
- **MLB** ghi lại mọi mutation vào SDME
- **QITE** đọc state qua SDME abstraction layer

---

## 4.2 MLB — Memory Ledger Book

### Vai trò
MLB là **append-only log** trên thiết bị, ghi lại mọi thay đổi (mutation) đối với một shard.

### Cấu trúc File
```
mlb/
├── active.log          # log đang ghi (hot)
├── segment_001.dat     # frozen segment
├── segment_002.dat
├── snapshot_20250101.json  # periodic snapshot
└── segment_roots.json  # Merkle roots of each segment
```

### Log Entry Format
```json
{
  "seq": 1234,
  "timestamp": "2025-01-01T00:00:00.000Z",
  "actor": "hi.t3g",
  "operation": "UPSERT_ARTIFACT",
  "entity_id": "kip/x/t3c/spc-sdme-v1",
  "payload_hash": "<sha256>",
  "prev_hash": "<sha256>"
}
```

### Chiến lược Log Pruning with Root Preservation

```
Vấn đề: Log tăng trưởng không giới hạn → tốn dung lượng

Giải pháp:
1. Đóng băng segment khi đạt threshold
2. Tính Merkle root của segment
3. Tạo snapshot của state hiện tại
4. Xóa nội dung log cũ, GIỮ LẠI segment roots

Kết quả:
- Tiết kiệm dung lượng đáng kể
- Vẫn đảm bảo replay được từ snapshot
- Merkle roots cho phép verify tính toàn vẹn
```

---

## 4.3 FRBE — Flat Resource Base Engine

### Vai trò
FRBE là kho lưu trữ **bất biến** cho các artifact đã sealed (C-block).

```yaml
type: immutable_store
stores: C-block (crystallized artifacts)
path: ha:/rrp/hkt/shards/<shard_id>/frbe/
access: read-only sau khi write
```

### Write Protocol
```
1. Artifact đạt canon status
2. Content được hash (SHA256)
3. Written to FRBE as C-block (hash-addressed)
4. Hash registered in PLB anchor
5. FRBE entry: immutable forever
```

---

## 4.4 SRBE — Sand Resource Base Engine

### Vai trò
SRBE ("Sandbase") là kho lưu trữ **linh hoạt** cho contribution lane và vibe tools.

```yaml
type: flexible_store
stores:
  - x/ lane artifacts (.ail files)
  - vibe tool outputs
  - JSON blobs (queryable)
path: ha:/rda/hkt-lite/sandbase/
```

### File Naming
```
entity_<entity_id>.json    # entity records
artifact_<record_id>.json  # artifact blobs
index_<shard_id>.json      # shard index snapshots
```

### SRBE vs FRBE

| Property | SRBE | FRBE |
|----------|------|------|
| Mutability | Mutable | Immutable |
| Lane | x/ (contribution) | canon/ & block/ |
| Query | JSON queryable | Hash-addressed |
| Sync | Local first | PLB anchored |

---

## 4.5 PLB — Poly Ledger Block

### Vai trò
PLB là **sổ cái toàn cục trên đám mây** — bản ghi hóa thạch bất biến cho toàn hệ thống.

```yaml
type: cloud_ledger
stores:
  - C-block archives (validated artifacts)
  - MLB segment root anchors (Merkle hashes)
  - Crystallization events
  - Multi-actor quorum records
```

### PLB Block Structure
```json
{
  "block_id": "<sha256>",
  "prev_block_id": "<sha256>",
  "timestamp": "...",
  "shard_id": "...",
  "anchor_type": "MLB_SEGMENT_ROOT | C_BLOCK | QUORUM_RECORD",
  "payload_hash": "<sha256>",
  "signers": ["hi.t3g", "aia.trae"],
  "signature": "..."
}
```

---

## 4.6 RAC — Reality A2A Channel

### Vai trò
RAC là **giao thức đồng bộ offline-first** giữa các thiết bị hoặc thiết bị ↔ cloud.

```yaml
sync_model: offline_first
direction: bidirectional (A2A)
unit: MLB delta packages
guarantee: deterministic_replay_at_receiver
```

### Sync Flow
```
Device A:
  1. Package MLB deltas since last sync
  2. Include version vector
  3. Encrypt + sign delta package
  4. Send via RAC

Device B (receiver):
  1. Verify signature
  2. Check version vector for conflicts
  3. Deterministic replay of deltas
  4. Update state.mmdb via SDME
  5. Resolve conflicts if any (MAKMP protocol)
```

---

## 4.7 C-block & F-block

### C-block — Crystallized Block ("Hóa thạch cứng")

```yaml
type: hard_fossil
properties:
  - Immutable: toàn bộ khối là hash-locked
  - Content-addressed: truy xuất qua SHA256 hash
  - Auditable: mọi write được PLB ghi nhận
use_cases:
  - CAP snapshot
  - Sealed KIB archives
  - Canonical specification records
```

### F-block — Flex Block ("Hóa thạch mềm")

```yaml
type: soft_fossil
properties:
  shell:
    - Vỏ ngoài là bất biến (hash-locked)
    - Shell chứa identity và routing info
  core:
    - Lõi bên trong linh hoạt
    - Có thể chứa current state của một entity
    - Query-able: supports QDSL queries
use_cases:
  - Actor Soul records (F-block với living core)
  - Entity state snapshots với live query support
  - Hybrid immutable/mutable data structures
```

### So sánh

```
C-block: [HASH SHELL] [FROZEN CONTENT]
                            ↑
                    immutable forever

F-block: [HASH SHELL] [CORE: queryable state]
                            ↑
                    can evolve within shell identity
```
