# Governance & Policy Rules

> **Zone:** `g/` (Governance / Gopia Rules)  
> **Owner:** CGE (CEO), CSA  
> **Status:** ACTIVE  
> **Path:** `ha:/.know/topics/hace-cli/g/governance-rules.md`

---

## Overview

Các luật pháp quản trị cho Hace CLI - ai có quyền gì, khi nào, dưới điều kiện nào.

---

## 1. Authority Hierarchy

```
Level 4 - EXECUTIVE (CEO)
├─ enforce:over-right (with HI-Key)
├─ k-mother:appeal
├─ Policy creation for all realms
└─ Command: any with HI-Key

Level 3 - ARCHITECT (CSA, CRD, CTO)
├─ all ar-sync commands
├─ lg:verify + lg:judge
├─ fem:me initialization
├─ cep:seal (with 2-sig)
├─ policy:push
└─ Full audit authority

Level 2 - ARTISAN (T3C, Cogen, Producers)
├─ nep:* (create, list, link)
├─ cep:* (sealed, publish)
├─ test, check, validate
└─ in-sync:* (read-only)

Level 1 - OPERATOR
├─ rip:harvest
├─ rdp:ingest
├─ lip:forge
├─ list, status, log
└─ check:syntax
```

---

## 2. Command Authorization Matrix

| Command | L4 | L3 | L2 | L1 | Requires |
|---------|----|----|----|----|----------|
| fem:new | ✓ | ✓ | ✓ | - | FEM spec |
| fem:me | ✓ | ✓ | - | - | ASC seal |
| nep:create | ✓ | ✓ | ✓ | - | - |
| cep:seal | ✓ | ✓* | - | - | *2-sig (L3) |
| cep:publish | ✓ | ✓ | ✓ | - | Ledger OK |
| lg:verify | ✓ | ✓ | - | - | - |
| lg:judge | ✓ | ✓ | - | - | CVED |
| k-mother:appeal | ✓ | - | - | - | HI-Key |
| enforce:--overlap | ✓ | - | - | - | - |
| enforce:--override | ✓ | ✓** | - | - | **CSA OK |
| enforce:--over-right | ✓ | - | - | - | HI-Key |
| policy:push | ✓ | ✓ | - | - | k-mother |
| seal | ✓ | ✓ | - | - | Multi-sig |
| audit | ✓ | ✓ | - | - | - |
| test | ✓ | ✓ | ✓ | ✓ | - |
| check | ✓ | ✓ | ✓ | ✓ | - |

---

## 3. Approval Workflows

### CEP:Seal Approval (Single-Sig @ L3)

```
User (L3) types "hace cep:seal ARN-..."
  ↓
System checks: Level 3+ ? YES
  ↓
System requests confirmation:
  ⚠️ This action is IRREVERSIBLE
  ? Confirm [y/N]:
  ↓
User confirms
  ↓
Engine frozen + Ledger commit
```

### CEP:Seal with Multi-Sig (L3 + 2 others required)

```
User (L3 CSA) types "hace cep:seal --multi-sig ARN-..."
  ↓
System initiates multi-sig collection:
  1. CSA (initiator)
  2. CRD (required)
  3. CTO (required)
  ↓
Notifications sent to CRD + CTO
  ↓
Waiting for signatures (timeout: 3600s)
  ↓
Once all signed → Auto Ledger commit
```

### Override Approval (L3, needs CSA OK)

```
User types "hace enforce --override vibe-check --reason 'XXX'"
  ↓
System checks: CSA approval needed? YES
  ↓
Sends request to CSA (with reason + context)
  ↓
CSA reviews + responds (has 300s window)
  ↓
If approved: Override activated (with auto-rollback)
If rejected: Command fails + audit entry
```

---

## 4. Boundary Enforcement Rules

### Core Boundary (RC-C / Fe-M)

```yaml
core_engine_rules:
  # Chỉ CSA/CRD/CTO + approved T3C producers
  creators: [CSA, CRD, CTO]
  producers: ["T3C_Cogen", "T3C_Producer", "Approved_Partners"]
  
  # Không được dùng thư viện ngoài
  allowed_imports:
    - base.aa      # Base library
    - sys.aa       # System library
    - core.aa      # Core utilities
    
  forbidden:
    - External vendors (unless wrapped in AMO)
    - Unsafe code (outside TEE)
    - Network access without proxy
    
  # Bắt buộc kiểm tra
  required_checks:
    - vibe-in-frame compliance
    - boundary enforcement
    - security audit
    - ledger commitment
```

### Edge Boundary (RC-E / 3-Space)

```yaml
edge_engine_rules:
  creators: [CSA, CRD, CTO, "Approved_Artisans"]
  
  allowed_imports:
    - base.aa
    - sys.aa
    - plugins.aa
    - vendor.* (with AMO wrapper)
    
  relaxed_checks:
    - vibe-in-frame (suggested, not required)
    - external dependencies allowed (with wrapping)
```

### Contained Boundary (RC-X / Micro)

```yaml
contained_engine_rules:
  creators: [L1_Operators]
  
  checks:
    - syntax only
    - no ledger requirement (optional)
```

---

## 5. Policy Deployment Gates

### Policy Scope Levels

```yaml
Local_Policy:
  scope: Single engine
  approver: FEM creator (L2+)
  example: "Apply rate limiting to payment-gateway"

Realm_Policy:
  scope: All engines in realm (r-d-v, airoz, etc.)
  approver: CSA + CEO
  example: "Enable strict logging for all EU engines"

Global_Policy:
  scope: All realms + zones
  approver: CEO only
  example: "Emergency security lockdown"
```

### Deployment Validation

```
Policy submission (CSA creates)
  ↓
Step 1: lg:verify (syntax + CVED compliance)
  ├─ PASS → Continue
  └─ FAIL → Reject + feedback

Step 2: k-mother:judge (canonical judgment)
  ├─ APPROVED → Continue
  └─ REJECTED → Need appeal

Step 3: policy:push (deployment)
  ├─ Affected engines notified
  ├─ Rollback ready (auto in 3600s if fail)
  └─ Ledger entry created
```

---

## 6. Audit & Compliance

### Mandatory Audits

```yaml
audit_triggers:
  - cep:seal (automatic CSA audit after)
  - enforce:--over-right (automatic forensic audit)
  - policy:push (automatic compliance check)
  - Any boundary violation
  - Any authority violation

audit_levels:
  quick: 5 min (syntax + signature)
  thorough: 30 min (full compliance)
  forensic: 1+ hour (code review + CSA analysis)
```

### Audit Rights

```yaml
who_can_audit: [CSA, CRD, CTO, CEO]
audit_scope:
  - Code review
  - Security analysis
  - Boundary compliance
  - Ledger integrity
  - Authority trail

audit_output:
  - AUD-report (canonical)
  - Ledger entry
  - Email to stakeholders
```

---

## 7. Emergency Procedures

### Reality Drift Detection

```
If any engine drifts from RC Frame:
  ├─ Automatic ALERT
  ├─ Notify CSA + FEM owner
  ├─ Suggest fix (auto or manual)
  └─ Ledger entry (red flag)
```

### Security Breach Response

```
If vulnerability detected:
  ├─ IMMEDIATE: Block engine state changes
  ├─ Call CEO (HI-Key required)
  ├─ Possible: enforce:--over-right (hardening)
  ├─ Forensic audit (mandatory)
  └─ Post-incident review
```

### Rollback Authority

```yaml
Who can rollback:
  L4 (CEO): any (with HI-Key)
  L3 (CSA/CRD): own creations
           : others if CSA consensus

What can rollback:
  - Engine to previous FEH
  - Policy to previous version
  - K-Mother judgments (via appeal)

Rollback constraints:
  - Creates immutable ledger entry
  - Previous state stays on record
  - Notifications to all stakeholders
```

---

## 8. Policy Amendments

### Amendment Authority

```yaml
Amendment_Types:
  Minor:     # Typo, formatting
    approver: [Owner]
    ledger: yes
    
  Major:     # Rule changes, scope expansion
    approver: [Owner, CSA, CEO]
    ledger: yes
    review_period: 7 days
    
  Critical:  # Security, compliance
    approver: [CSA, CEO]
    ledger: yes
    review_period: 30 days
    immediate: Allowed (retroactive approval)
```

---

## 9. Development Notes

- [ ] RBAC engine (roles + permissions)
- [ ] Approval workflow automation
- [ ] Multi-sig orchestration
- [ ] Audit trail immutability
- [ ] Policy language (DSL)
- [ ] Compliance reporting dashboard
- [ ] Incident response toolkit
- [ ] SLA monitoring
