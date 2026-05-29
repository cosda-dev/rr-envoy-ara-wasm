# Experimental Commands & Prototypes

> **Zone:** `x/` (Experimental)  
> **Owner:** CTO, T3C  
> **Status:** PROPOSED  
> **Path:** `ha:/.know/topics/hace-cli/x/experimental-features.md`

---

## Overview

Các tính năng thử nghiệm được phát triển ở T3C HQ. Những tính năng này chưa được promote lên Canon, nhưng đã sẵn sàng để early adopters thử nghiệm.

---

## 1. A2A Protocol Tunneling (Ant Tubes)

### `hace a2a:establish <agent1> <agent2> [--mode <mode>]`

Thiết lập một Ant Tube (đường ống an toàn) giữa 2 Agents.

**Parameters:**
```
agent1, agent2       Agent IDs (e.g., AIA_Assemble, AIA_Producer)
--mode              shared | reserved | broadcast
--encrypt           TLS | AKM-native (default: AKM-native)
--timeout           Connection timeout (default: 3600s)
```

**Experimental Features:**
- Automatic deadlock detection
- Bandwidth throttling
- Priority queue for critical messages

**Example:**
```bash
$ hace a2a:establish AIA_Assemble AIA_Producer --mode reserved --encrypt AKM-native

┌──────────────────────────────┐
│ Ant Tube Establishment       │
├──────────────────────────────┤
│ Endpoint 1: AIA_Assemble     │
│ Endpoint 2: AIA_Producer     │
│ Mode: Reserved               │
│ Encryption: AKM-native       │
│ Status: ⏳ Negotiating        │
└──────────────────────────────┘

✓ Ant Tube established: ANT-2026-D5E6
✓ Bandwidth: 10MB/s
✓ Auth: Mutual TLS (AKM)

Next: hace a2a:send ANT-2026-D5E6 "<RC Entry>"
```

---

### `hace a2a:send <ant_tube_id> <payload> [--callback <frame_id>]`

Gửi một RC Entry hoặc command qua Ant Tube.

**Example:**
```bash
$ hace a2a:send ANT-2026-D5E6 payload.json --callback RCA9867

Sending A2A Request:
  Tube: ANT-2026-D5E6
  Payload Size: 2.3 KB
  Callback Frame: RCA9867

✓ Request sent
✓ Waiting for response...

Response received (120ms):
  Status: SUCCESS
  Artifact ID: ARN-CEP-2026-STRP-V1
  Next: Callback to Auditor Agent
```

---

## 2. Fractal Engine Hierarchies

### `hace fractal:init <parent_engine> [--depth <n>] [--branch <factor>]`

Khởi tạo một cây Fractal Engines.

**Parameters:**
```
parent_engine       Parent engine ARN
--depth <n>         Chiều sâu tối đa của cây (default: 5)
--branch <factor>   Branching factor (default: 3)
--template <id>     Template cho child engines
```

**Example:**
```bash
$ hace fractal:init ARN-FEM-2026-ROOT --depth 3 --branch 2

Creating Fractal Hierarchy:

Level 0 (Root):
  └─ ARN-FEM-2026-ROOT

Level 1 (Core Engines):
  ├─ ARN-FEM-2026-CORE-A
  └─ ARN-FEM-2026-CORE-B

Level 2 (Sub-modules):
  ├─ ARN-FEM-2026-MODULE-A1
  ├─ ARN-FEM-2026-MODULE-A2
  ├─ ARN-FEM-2026-MODULE-B1
  └─ ARN-FEM-2026-MODULE-B2

```

---

## 3. Dynamic Resource Allocation

### `hace resource:allocate <engine_id> --cpu <n> --memory <mb> --bandwidth <mbps>`

Allocated động resources cho engine.

**Experimental:**
- Auto-scaling based on load
- Predictive resource dimensioning
- Cost optimization

---

## 4. Interactive Prompt Mode

### `hace interactive` (or `hace i`)

Mở chế độ interactive - giống Laravel Artisan's interactive shell.

**Features:**
```
hacer> fem:new payment-gateway

? Engine name: payment-gateway
? Boundary mode: [contained|edge|core] core
? Scale: [micro|macro|mega] macro
? Template: [default|...] default

Create engine? [y/N] y
```

---

## 5. Configuration File Support

### `hace config:init [--template <tpl>]`

Tạo file `Hacefile` (hoặc `hacejson`) để lưu config.

**Example (`Hacefile`):**
```toml
[project]
name = "Payment Gateway"
root_engine = "ARN-FEM-2026-PGWY"
boundary = "core"

[workspace]
helio_realm = "ho://default"
gopia_realm = "go://c/ros"
allio_realm = "ao://default"

[developers]
owner = "CTO"
co_owners = ["CSA", "CRD"]

[sync]
auto_ledger_commit = true
a2a_mode = "reserved"
```

### `hace config:apply [--file <path>]`

Áp dụng config từ file.

---

## 6. Visualization & Dashboards

### `hace visualize --engine <id> [--format <fmt>]`

Hiển thị sơ đồ kiến trúc của Engine.

**Formats:**
- `ascii`: Terminal art
- `svg`: Scalable vector
- `json`: Data export for external tools

---

### `hace dashboard [--port <port>] [--open]`

Khởi động web dashboard (thử nghiệm).

```bash
$ hace dashboard --port 3000 --open

Starting Hace Dashboard...
✓ Server running at http://localhost:3000
✓ Opening in browser...

Features:
  • Real-time engine status
  • Ledger transaction history
  • Audit trails
  • Performance metrics
```

---

## 7. CLI Plugin System

### `hace plugin:install <plugin_name>`

Cài đặt plugin cho CLI.

**Community Plugins:**
- `@hace/plugin-deployment`: Advanced deployment orchestration
- `@hace/plugin-monitoring`: Real-time monitoring integration
- `@hace/plugin-documentation`: Auto-docs generation

---

## 8. Development Notes

- [ ] A2A protocol implementation (Go)
- [ ] Fractal engine template system
- [ ] Interactive CLI using rusoline/dialoguer
- [ ] Hacefile parser (TOML + custom syntax)
- [ ] Web dashboard (Rust + frontend framework)
- [ ] Plugin system architecture
- [ ] Performance benchmarking suite
- [ ] Integration tests with Helio mock

---

## ⚠️ WARNING: Experimental Features

Những tính năng này có thể:
- Thay đổi API không có warning
- Bị xóa hoặc refactor
- Không được hỗ trợ trên production

**Để thử:**  
1. Enable experimental mode: `export HACE_EXPERIMENTAL=1`
2. Đọc docs trước: `hace <cmd> --help`
3. Test trên dev environment trước
4. Report bugs/feedback tới T3C HQ

---

## Promotion Criteria

Để một tính năng từ `x/` được promote thành `d/` (draft) rồi cuối cùng `c/` (canon):

1. **30-day stability:** Chạy smooth trong 30 ngày
2. **Test coverage ≥ 90%:** Unit + integration tests
3. **CSA audit pass:** Independent review
4. **CEO sign-off:** Final approval
5. **Documentation complete:** README + examples
6. **User feedback:** Positive feedback từ 5+ early adopters
