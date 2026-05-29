# LG-Sync Commands (Legal & Governance)

> **Zone:** `d/` (Draft/Development)  
> **Owner:** CSA, CTO  
> **Status:** ACTIVE DEVELOPMENT  
> **Path:** `ha:/.know/topics/hace-cli/d/lg-sync-commands.md`

---

## Overview

Nhóm lệnh **LG-Sync** quản lý T3G (Gopia Judicial) - nơi phán xử pháp lý và đẩy chính sách xuống các cõi.

### Command Groups

```
lg-sync/
├── lg:*             (Legal verification)
├── k-mother:*       (K-Mother judgment)
└── policy:*         (Policy enforcement)
```

---

## 1. LG Commands (Legal Verification)

### `hace lg:verify <artifact> [--cved <standard>] [--sigchain <chain>]`

Kiểm tra tính hợp lệ của artifact/package theo RC Law.

**Parameters:**
```
artifact            Path to artifact (engine, NEP, CEP)
--cved <std>        CVED standard (default: era5-default)
--sigchain <chain>  Signature chain ID
--deep              Perform semantic analysis (slow)
```

**Output:**
```yaml
verification_result:
  status: PASS | FAIL | WARNING
  artifact_id: string
  cved_standard: string
  signature_valid: bool
  boundary_check: bool
  authority_check: bool
  issues: []
```

**Example:**
```bash
$ hace lg:verify ARN-CEP-2026-PGWY-V1 --cved era5-default

┌────────────────────────────────┐
│ Legal Verification Result      │
├────────────────────────────────┤
│ Status:      ✓ PASS            │
│ CVED:        Era 5 Default     │
│ Signature:   ✓ Valid           │
│ Boundary:    ✓ Compliant       │
│ Authority:   ✓ CSA + CEO       │
│ Issues:      0                 │
└────────────────────────────────┘

Ready for judgment (lg:judge)
```

---

### `hace lg:sigchain <artifact> [--print] [--export <format>]`

Hiển thị chuỗi ký số của artifact.

**Example Output:**
```
Signature Chain - ARN-CEP-2026-PGWY-V1

1. FEM Creation (2026-03-15)
   └─ Signed by: CTO
   └─ Hash: 0xAB12...
   └─ Timestamp: 1739785200

2. NEP Assembly (2026-03-16)
   └─ Signed by: Cogen (T3C)
   └─ Hash: 0xCD34...
   └─ Timestamp: 1739871600

3. CEP Crystallization (2026-03-18)
   └─ Signed by: CSA
   └─ Hash: 0xEF56...
   └─ Timestamp: 1739955202

4. LG Verification (2026-03-19)
   └─ Signed by: CSA
   └─ Hash: 0x1A2B...
   └─ Timestamp: [pending]

→ Next: lg:judge
```

---

## 2. K-Mother Commands (Judgment)

### `hace k-mother:judge <artifact> [--enforce] [--override]`

Triệu hồi phán quyết tối cao từ K-Mother (hệ thống pháp lý tối cao).

**Authority:** L3+ (CSA) | L4 with `--override` (CEO)

**Example:**
```bash
$ hace k-mother:judge ARN-CEP-2026-PGWY-V1 --enforce

┌──────────────────────────────┐
│ K-Mother Judgment            │
├──────────────────────────────┤
│ Artifact:  ARN-CEP-2026-...  │
│ CVED:      Era 5 Default     │
│ Verdict:   ✓ APPROVED        │
│ Binding:   Yes               │
│ Ledger:    Committed         │
│ TX Hash:   0xKM123...        │
└──────────────────────────────┘

Judgment is now CANONICAL.
All zones must comply.
```

---

### `hace k-mother:appeal <judgment_id> [--reason <text>] [--escalate]`

Kháng cáo một phán quyết (chỉ L4/CEO).

**Authority:** L4 (CEO only)

**Safety:**
- Yêu cầu HI-Key
- Tạo audit trail
- Ledger ghi lại appeal

---

## 3. Policy Commands

### `hace policy:push <policy_file> [--realm <realm>] [--version <ver>]`

Đẩy chính sách xuống các cõi.

**Parameters:**
```
policy_file         Path to policy file (YAML/AIL)
--realm <realm>     Target realm (r-d-v, airoz, etc.)
--version <ver>     Policy version (default: auto-increment)
--force             Bypass safety checks (CEO only)
```

**Example:**
```bash
$ hace policy:push policies/payment-service-policy.yaml --realm r-d-v

┌───────────────────────────┐
│ Policy Push Workflow      │
├───────────────────────────┤
│ Policy: payment-service   │
│ Version: 1.0.0            │
│ Target Realm: r-d-v       │
│ Engines Affected: 3       │
└───────────────────────────┘

? Confirm policy distribution [y/N]: y
✓ Policy verified (lg:verify)
✓ Policy judged (k-mother:judge)
✓ Pushed to realm: r-d-v

Deployment Status:
  ├─ payment-gateway: ✓ Updated
  ├─ stripe-adapter:  ✓ Updated
  └─ ledger-sync:     ⏳ Waiting

→ Monitor with: hace policy:status POL-PMTSERV-1.0.0
```

---

### `hace policy:list [--realm <realm>] [--active-only]`

Liệt kê tất cả chính sách.

---

### `hace policy:status <policy_id> [--details]`

Kiểm tra trạng thái deployment của một chính sách.

---

### `hace policy:rollback <policy_id> [--to-version <ver>] [--realm <realm>]`

Quay lại version trước đó của chính sách.

**Authority:** L3+ (CSA)

---

## 4. Compliance Frameworks

### Built-in Standards

```yaml
cved_standards:
  era5-default:
    - Boundary enforcement
    - Authority verification
    - FEH hash integrity
    - Ledger commitment
    - Vibe-in-frame compliance
    
  security-strict:
    era5-default +
    - Code audit (CSA)
    - Cryptographic verification
    - TEE execution proof
    
  financial-grade:
    security-strict +
    - Regulatory audit (external CPA)
    - Compliance certification
    - Liability insurance
```

---

## 5. Audit & Evidence

### `hace lg:audit <artifact> [--level <level>] [--export <format>]`

Tạo audit report chi tiết.

**Levels:**
- `quick` (5 min): Syntax + signature
- `thorough` (30 min): Full compliance check
- `forensic` (1+ hour): Code review + CSA analysis

---

## 6. Development Notes

- [ ] Policy DSL parser (YAML + custom syntax)
- [ ] K-Mother judgment engine
- [ ] Cross-realm policy sync
- [ ] Compliance dashboard
- [ ] Audit trail visualization
- [ ] Appeal workflow automation
- [ ] Integration with Allio/Gopia governance
