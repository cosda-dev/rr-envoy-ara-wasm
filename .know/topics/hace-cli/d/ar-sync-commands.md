# AR-Sync Commands (Architecture & Forge)

> **Zone:** `d/` (Draft/Development)  
> **Owner:** CTO, CSA  
> **Status:** ACTIVE DEVELOPMENT  
> **Path:** `ha:/.know/topics/hace-cli/d/ar-sync-commands.md`

---

## Overview

Nhóm lệnh **AR-Sync** quản lý T3C HQ (Milky) - nơi đúc **NEP (Engine Part)** và **CEP (Crystallized Engine Product)**.

### Command Groups

```
ar-sync/
├── fem:*         (FEM - Foundation Engine Management)
├── nep:*         (NEP - Engine Part creation)
├── cep:*         (CEP - Crystallization & Seal)
└── blueprint:*   (Blueprint audit & compile)
```

---

## 1. FEM Commands (Foundation Engine Management)

### `hace fem:new <name> [--boundary <mode>] [--scale <size>]`

Khởi tạo một Engine mới theo FEM spec.

**Parameters:**
```
name                Tên engine (e.g., "payment-gateway")
--boundary <mode>   contained | edge | core (default: auto-detect)
--scale <size>      micro | macro | mega (default: auto)
--parent <id>       Parent engine ID (cho Fractal hierarchies)
--template <tpl>    Base template ID
```

**Output:**
```yaml
engine:
  id: ARN
  feh_hash: string         # FEH-based naming
  folder_structure: []
  boundary_mode: enum
  created_timestamp: int64
```

**Example:**
```bash
$ hace fem:new payment-gateway --boundary core --scale macro

┌──────────────────────────────┐
│ Engine Created Successfully  │
├──────────────────────────────┤
│ ID:       ARN-FEM-2026-PGWY  │
│ FEH Hash: 0xAB12CD34...      │
│ Scale:    MACRO              │
│ Boundary: CORE               │
│ Path:     /infra/core/...    │
└──────────────────────────────┘

✓ Folders ready:
  /infra/core/payments/
  ├── rc.yaml
  ├── meta.toml
  ├── rc.signature
  └── [engine_modules]/
```

---

### `hace fem:list [--filter <pattern>] [--format <fmt>]`

Liệt kê tất cả Engines.

**Flags:**
- `--filter pattern`: Search by name/ID
- `--format json|yaml|table`: Output format

**Example Output:**
```
┌────────────────────────────────────────────────────┐
│ Engines (9 total)                                  │
├──────┬──────────────────┬──────┬────────┬─────────┤
│ ID   │ Name             │ FEH  │ Bound. │ Status  │
├──────┼──────────────────┼──────┼────────┼─────────┤
│ FEM1 │ payment-gateway  │ 0xAB │ CORE   │ ACTIVE  │
│ FEM2 │ auth-service     │ 0xCD │ EDGE   │ TESTING │
│ FEM3 │ data-sync        │ 0xEF │ CORE   │ SEALED  │
└──────┴──────────────────┴──────┴────────┴─────────┘
```

---

### `hace fem:me [--init]`

Khởi tạo hoặc lấy thông tin **Mother Engine** của workspace.

**Authority:** L3+ (Architect)

**Example:**
```bash
$ hace fem:me --init

┌─────────────────────────┐
│ Initialize Mother Eng.  │
├─────────────────────────┤
│ Requires:               │
│ • HI-Key (CEO sign-off) │
│ • ASC Seal              │
└─────────────────────────┘

? Confirm initialization [y/N]: y
? CEO Key (leave empty to skip): [hidden]

✓ Mother Engine initialized
  ID: MEM-HACE-2026-ROOT
  FEH: 0x1A2B3C4D...
  Seal: [signed CEO]
```

---

## 2. NEP Commands (Engine Part)

### `hace nep:create <part_name> --engine <target> [--type <type>]`

Tạo một NEP (semi-finished component) cho engine.

**Parameters:**
```
part_name           Tên part (e.g., "plg-stripe-payment")
--engine <id>       Target engine ARN
--type <type>       plugin | adapter | driver | module
--vibe <style>      rust | dart | go | py
--boundary <mode>   Scope của part
```

**Example:**
```bash
$ hace nep:create plg-stripe-payment --engine ARN-FEM-2026-PGWY --type plugin --vibe rust

✓ NEP created: NEP-STRP-001
✓ Scaffold Rust skeleton:
  src/lib.rs
  src/handlers/
  Cargo.toml

→ Next: hace nep:link (if cross-engine)
```

---

### `hace nep:link <nep_id> <target_nep_id> [--port <port_name>]`

Kết nối hai NEP qua một port.

**Example:**
```bash
$ hace nep:link NEP-PGWY-001 NEP-STRP-001 --port "payment.execute"

✓ Link established:
  PGWY.execute → STRP.handle_payment
  Port name: payment.execute
  Authority: ARN-level binding
```

---

## 3. CEP Commands (Crystallization)

### `hace cep:seal <engine_name> [--force] [--memo <note>]`

Đóng băng Logic của Engine, chốt FEH, ghi Ledger.

**Authority:** L3+ (CSA, CRD, CTO)

**Safety:**
- Yêu cầu xác nhận lần 2
- Tạo backup dự phòng
- Ledger commit bắt buộc

**Example:**
```bash
$ hace cep:seal payment-gateway --memo "Payment v1.0 production release"

┌──────────────────────────────────────┐
│ ⚠️  Crystallization Warning            │
├──────────────────────────────────────┤
│ This action is IRREVERSIBLE!          │
│ • Logic will be frozen                │
│ • FEH hash will be committed          │
│ • Poly Ledger entry required          │
└──────────────────────────────────────┘

? Confirm crystallization [y/N]: y
? Memo: Payment v1.0 production release

✓ Engine crystallized:
  ID:          ARN-CEP-2026-PGWY-V1
  FEH:         0xAB12CD34EF567890
  Ledger TX:   0xLEDGER123...
  Timestamp:   1739955202
  
→ Engine now read-only until next Refine
```

---

### `hace cep:publish [--realm <realm>] [--release-notes <file>]`

Đẩy CEP đã kết tinh vào Helio Cloud.

**Parameters:**
```
--realm <realm>      Target realm (default: ho://default)
--release-notes <f>  Path to release notes file
--cdn-cache          Enable CDN caching (default: true)
```

---

## 4. Blueprint Commands

### `hace blueprint:audit <engine_id> [--deep] [--auto-fix]`

Kiểm tra Blueprint của Engine theo FEM compliance.

**Example:**
```bash
$ hace blueprint:audit ARN-FEM-2026-PGWY --deep

✓ Blueprint audit: PASS (94/100)
  ├── Folder structure: ✓
  ├── rc.yaml compliance: ✓
  ├── RC Frame match: ✓
  ├── Vibe-in-frame: ✓
  ├── Boundary enforcement: ✓
  ├── Security constraints: ⚠️  Minor: unused import
  └── Ledger sync: ✓

Warnings: 1
Recommendations: Auto-fix? [y/N]:
```

---

### `hace blueprint:compile <engine_id> [--target <target>] [--release]`

Compile blueprint thành artifact.

**Modes:**
- `--debug`: Development build
- `--release`: Optimized production build

---

## 5. Vibe-in-Frame Validation

Tất cả NEP/CEP phải tuân thủ "Vibe" định nghĩa trong RC Frame:

```yaml
rc_frame: RCC1236
vibe:
  language: rust
  style: "Actor-based AMO"
  constraints:
    - "No unsafe code outside TEE"
    - "Required imports: base.aa, sys.aa"
    - "Max lines per function: 50"
```

CLI tự động validate:

```bash
$ hace cep:seal -vibe-check

✓ Vibe-in-Frame check:
  Frame: RCC1236
  Violations: 0
  Ready for crystallization
```

---

## 6. Development Notes

- [ ] FEM blueprint generation (Tera templates)
- [ ] RC Frame parser & validator
- [ ] Vibe enforcement engine
- [ ] NEP linking graph visualization
- [ ] CEP publish to multiple realms
- [ ] Rollback support (last N crystallizations)
- [ ] Integration with T3C HQ
