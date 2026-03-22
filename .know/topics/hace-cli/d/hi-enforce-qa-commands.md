# HI-Enforce & QA Commands

> **Zone:** `d/` (Draft/Development)  
> **Owner:** CSA, CTO  
> **Status:** ACTIVE DEVELOPMENT  
> **Path:** `ha:/.know/topics/hace-cli/d/hi-enforce-qa-commands.md`

---

## Part 1: HI-Enforce Commands (The Sovereignty)

Những lệnh này cho phép **HI (Gà Tổng/CEO)** bẻ lái thực tại.

### Sovereignty Levels

```
Level 1 - Soft Adjust (--enforce)
├─ Điều chỉnh nhẹ, không nguy hiểm
├─ Không cần key
└─ Ví dụ: Tăng timeout, thay resource group

Level 2 - Override (--override)
├─ Ghi đè policy/standard
├─ Cần CSA approval
└─ Ví dụ: Bypass vibe-in-frame check (một lần)

Level 3 - Force (--over-right --force)
├─ Ghi đè cưỡng bức, có nguy cơ
├─ PHẢI có HI-Key
└─ Ví dụ: Rollback CEP đã sealed, force deploy
```

---

## 1. Enforce Commands

### `hace enforce --overlap [--zone <zone>] [--drift <value>]`

Điều chỉnh "overlap" (vùng giao nhau) giữa các realm/zone.

**Parameters:**
```
--zone <zone>       Khu vực adjust (default: all)
--drift <value>     Mức độ điều chỉnh (0.1 ~ 1.0)
--simulate          Simulate trước khi apply
```

**Example:**
```bash
$ hace enforce --overlap --zone airoz --drift 0.5 --simulate

Simulating overlap adjustment for Airoz zone:
  Current engines: 24
  Affected by drift: 16
  Risk level: MEDIUM

? Confirm adjustment [y/N]: y

✓ Overlap adjusted
  Timestamp: 1739955202
  Ledger TX: 0xENC001...
```

---

### `hace enforce --override <module> [--reason <text>] [--duration <sec>]`

Ghi đè một module/policy một lần.

**Safety:**
- Yêu cầu CSA approval
- Tự động rollback sau `--duration` (default: 3600s)
- Ghi audit log

**Example:**
```bash
$ hace enforce --override vibe-check:payment-gateway --reason "Emergency hotfix" --duration 1800

⚠️  Override Request
   Module: vibe-check:payment-gateway
   Duration: 30 minutes
   Reason: Emergency hotfix

Waiting for CSA approval... [⏳ pending]

Once approved:
✓ Override activated at 1739955202
✓ Auto-expires at 1739956902 (in 30 min)
✓ Audit entry: OVR-2026-A1B2
```

---

### `hace enforce --over-right <engine_id> --force [--reason <text>]`

Ghi đè cưỡng bức một engine.

**Authority:** L4 (CEO) ONLY

**Danger Zone:**
- Yêu cầu HI-Key (not stored on disk)
- Tạo irreversible history entry
- Thông báo ngay cho CSA + CRD

**Example:**
```bash
$ hace enforce --over-right ARN-FEM-2026-PGWY --force --reason "Critical security patch"

┌──────────────────────────────┐
│ ⚠️  CRITICAL OVERRIDE REQUEST  │
├──────────────────────────────┤
│ Engine:     ARN-FEM-2026-PGWY│
│ Force Mode: YES              │
│ Requires:   HI-Key (CEO)     │
│ Reason:     Security patch   │
└──────────────────────────────┘

Enter HI-Key (or press Ctrl+C to cancel): [hidden]

✓ HI-Key verified (signature: 0xCEO123...)
⚠️  OVERRIDE ACTIVATED

Notifications sent:
  ├─ CSA: Alert + Full audit
  ├─ CRD: Confirmation
  └─ Ledger: Immutable entry

Engine now in OVERRIDE mode.
Next step: deploy + validate
```

---

## 2. Seal Commands (Reality Commitment)

### `hace seal <engine_id> [--memo <note>] [--multi-sig]`

Chốt engine vào Poly Ledger (final commitment).

**Authority:** L3+ (CSA, CRD, CTO)

**Difference from `cep:seal`:**
- `cep:seal`: Freeze logic (Artisan level)
- `hace seal`: Commit to ledger (Reality level)

**Example:**
```bash
$ hace seal ARN-CEP-2026-PGWY-V1 --memo "Production release v1.0.0"

✓ Multi-sig collection:
  ├─ CSA:     ✓ signed
  ├─ CRD:     ⏳ waiting
  └─ CTO:     ⏳ waiting

Waiting for signatures... (timeout: 3600s)
Once all signed: Ledger commit (irreversible)
```

---

## 2. QA Commands (Quality Assurance)

### `hace check [--all] [--fix]`

Kiểm tra nhanh cú pháp và FEM compliance.

**Parameters:**
```
--all               Check tất cả engines (default: current dir)
--fix               Auto-fix issues nếu có thể
--strict            Strict mode (fail on warnings)
```

**Example:**
```bash
$ hace check --all --strict

Checking all engines (9 total):

payment-gateway (ARN-FEM-2026-PGWY):
  ├─ Syntax: ✓
  ├─ FEM Compliance: ✓
  ├─ RC.yaml: ✓
  └─ Structure: ✓

auth-service (ARN-FEM-2026-AUTH):
  ├─ Syntax: ✓
  ├─ FEM Compliance: ⚠️  Minor: Unused variable
  ├─ RC.yaml: ✓
  └─ Structure: ✓

...

Summary: 8/9 passed (1 warning)
```

---

### `hace test [--engine <id>] [--verbose] [--coverage]`

Chạy Invariant Tests.

**Flags:**
```
--engine <id>       Test specific engine
--verbose           Detailed output
--coverage          Show code coverage
--parallel          Run tests in parallel (default)
```

**Example:**
```bash
$ hace test --engine ARN-FEM-2026-PGWY --coverage

Running Invariant Tests (payment-gateway):

test_boundary_enforcement ............... ✓ (45ms)
test_ledger_consistency ..................... ✓ (120ms)
test_vibe_in_frame ....................... ✓ (30ms)
test_authority_checks ................... ✓ (55ms)

Coverage: 94.2% (↑ 2.1% from last run)
Summary: 4/4 passed in 250ms
```

---

### `hace audit [--engine <id>] [--deep] [--csa-approval]`

Kiểm tra độc lập từ CSA/Auditor Agent.

**Authority:** L3+ (CSA, CRD, CTO)

**Example:**
```bash
$ hace audit --engine ARN-FEM-2026-PGWY --deep --csa-approval

⏳ Requesting CSA audit (deep level)...
   - Code review
   - Logic verification
   - Security analysis
   - Compliance check

Estimated time: 30-60 minutes

? Queue audit? [y/N]: y

Audit queued: AUD-2026-B3C4
Status: https://helio.io/audits/AUD-2026-B3C4
```

---

### `hace validate [--engine <id>] [--frame <frame_id>]`

Kiểm tra compliance với RC Frame.

**Example:**
```bash
$ hace validate --engine ARN-FEM-2026-PGWY --frame RCC1236

Validating against RC Frame RCC1236:

✓ Vibe: Rust + Actor AMO
✓ Required imports: base.aa, sys.aa
✓ No unsafe code outside TEE
✓ Function size: max 48 lines (avg)
✓ Boundary: CORE compliant

Status: ✓ PASS - Ready for production
```

---

## 3. Meta Commands

### `hace list [--type <type>] [--status <status>] [--format <fmt>]`

Liệt kê engines/NEPs/CEPs/artifacts.

**Options:**
```
--type    fem | nep | cep | policy | all
--status  draft | testing | sealed | published
--format  table | json | yaml | csv
```

---

### `hace status [--engine <id>] [--verbose]`

Trạng thái hiện tại của engine/workspace.

---

### `hace log [--engine <id>] [--limit <n>] [--filter <pattern>]`

Xem transaction log từ Poly Ledger.

---

### `hace sync [--with <realm>] [--force]`

Đồng bộ hóa với Helio/AKM.

---

## 4. Development Notes

- [ ] HI-Key management (secure storage)
- [ ] Multi-sig automation
- [ ] Test framework (Rust + QuickCheck)
- [ ] Coverage reporting (LCOV format)
- [ ] CSA auditor integration
- [ ] Ledger sync protocols
- [ ] Emergency override procedures
- [ ] Alert system (Discord/Slack)
