# In-Sync Commands (Input Intent Control)

> **Zone:** `d/` (Draft/Development)  
> **Owner:** CTO, CSA  
> **Status:** ACTIVE DEVELOPMENT  
> **Path:** `ha:/.know/topics/hace-cli/d/in-sync-commands.md`

---

## Overview

Nhóm lệnh **In-Sync** điều khiển giai đoạn thu thập RIP, tiếp nhận RDP, và đúc ý chí (Forge Intent).

### Command Groups

```
in-sync/
├── rip:*         (RIP Harvest - Thu hoạch yêu cầu)
├── rdp:*         (RDP Ingest - Tiếp nhận nhu cầu)
└── lip:*         (LIP Forge - Đúc logic ý chí)
```

---

## 1. RIP Commands (Requirements Input Process)

### `hace rip:harvest [--zone <zone>] [--strict]`

Khởi tạo quá trình thu hoạch ý tưởng thô từ quá trình kinh doanh.

**Quyền:** L1+ (Operator)

**Parameters:**
```
--zone <zone>     Khu vực RIP cần harvest (default: current project)
--strict          Validate strictly theo FEM spec
--force           Bypass cảnh báo
```

**Output:**
```yaml
harvest_session:
  session_id: uuid
  timestamp: int64
  zone: string
  items_collected: int
  next_step: "rdp:ingest"
```

**Example:**
```bash
# Thu hoạch RIP từ zone "payment"
$ hace rip:harvest --zone payment --strict
✓ Collected 24 RIP items
✓ Session: RIP-2026-0319-A1B2
→ Next: hace rdp:ingest RIP-2026-0319-A1B2
```

---

### `hace rip:list [--session <id>] [--filter <pattern>]`

Liệt kê tất cả RIP đã collect.

**Example:**
```bash
$ hace rip:list --session RIP-2026-0319-A1B2 --filter "payment"

┌─────────────────────────────────────────────────────┐
│ RIP Items (payment filter)                          │
├──────┬────────────────────────────────┬──────┬──────┤
│ ID   │ Description                    │ Zone │ Mode │
├──────┼────────────────────────────────┼──────┼──────┤
│ RIP1 │ Create poly-ledger gateway     │ pmt  │ CORE │
│ RIP2 │ Validate transaction signature │ sec  │ EDGE │
│ RIP3 │ Update exchange rate feed      │ data │ CORE │
└──────┴────────────────────────────────┴──────┴──────┘
```

---

### `hace rip:sanitize [--session <id>] [--auto-fix]`

Làm sạch RIP theo chuẩn FEM.

**Safety:**
- Yêu cầu xác nhận trước auto-fix
- Tạo backup dự phòng

---

## 2. RDP Commands (Requirement Delivery Process)

### `hace rdp:ingest <rip_session_id> [--boundary <mode>]`

Tiếp nhận RIP và chuyển thành RDP (Requirement Delivery Package).

**Parameters:**
```
rip_session_id      ID của RIP session từ rip:harvest
--boundary <mode>   contained | edge | core (default: auto-detect)
```

**Output:**
```yaml
rdp:
  session_id: uuid
  rip_reference: string
  boundary_mode: enum
  items: int
  next_step: "lip:forge"
```

**Example:**
```bash
$ hace rdp:ingest RIP-2026-0319-A1B2 --boundary core
✓ RIP verified: 24 items
✓ RDP created: RDP-2026-0319-C3D4
✓ Boundary: CORE (no external deps allowed)
→ Next: hace lip:forge RDP-2026-0319-C3D4
```

---

### `hace rdp:validate <rdp_session_id> [--deep]`

Kiểm tra RDP theo RC Frame spec.

**Flags:**
- `--deep`: Kiểm tra semantic coherence (slow, requires CSA)

---

## 3. LIP Commands (Logic Intent Process)

### `hace lip:forge <rdp_session_id> [--frame <frame_id>] [--vibe <style>]`

Đúc ý chí từ RDP + RC Frame.

**Parameters:**
```
rdp_session_id      ID của RDP package
--frame <id>        RC Frame ID (default: auto-detect)
--vibe <style>      Design vibe: rust|dart|go|py (default: auto)
```

**Output:**
```yaml
lip_intent:
  intent_id: uuid
  original_rdp: string
  rc_frame: string
  design_vibe: string
  teleport_target: path
  executor_recommendation: actor
```

**Example:**
```bash
$ hace lip:forge RDP-2026-0319-C3D4 --frame RCC1236 --vibe rust

┌─────────────────────────────────────┐
│ Intent Forged Successfully          │
├─────────────────────────────────────┤
│ Intent ID:  LIP-2026-0319-E5F6      │
│ Frame:      #RCC1236                │
│ Vibe:       Rust + AMO              │
│ Target:     /infra/core/payment/    │
│ Executor:   AIA_Producer_Rust       │
└─────────────────────────────────────┘

→ Next: hace nep:build LIP-2026-0319-E5F6
```

---

### `hace lip:validate <intent_id> [--semantic]`

Kiểm tra intent được đúc có đúng chuẩn không.

---

## 4. Pipeline Integration

```
rip:harvest → rip:sanitize → rdp:ingest → lip:forge → (ar-sync pipeline)
```

Có thể chain commands:

```bash
# One-shot from RIP to Intent
$ hace in-sync:flow --zone payment --frame RCC1236 --auto

✓ RIP harvest: 24 items (RIP-...)
✓ RDP ingest: boundary CORE (RDP-...)
✓ LIP forge: intent created (LIP-...)
→ Ready for ar-sync
```

---

## 5. Development Notes

- [ ] RIP storage backend (SQLite / Helio)
- [ ] RDP schema validation (JSON Schema + RC Frame)
- [ ] LIP semantic analyzer (Claude CSA integration)
- [ ] Batch processing support
- [ ] Import from external sources (YAML, JSON files)
- [ ] Export reports (CSV, HTML)
