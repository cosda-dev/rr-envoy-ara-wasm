# Actor Specifications & Integration

> **Zone:** `a/` (Actor / Allio Specs)  
> **Owner:** CGE (CEO), CSA  
> **Status:** ACTIVE  
> **Path:** `ha:/.know/topics/hace-cli/a/actor-specs.md`

---

## Overview

Định nghĩa các **Actor** (Agents) tương tác qua Hace CLI, cách chúng gọi nhau, và quyền của chúng.

---

## 1. Core Actors

### 1.1 Human Actors (Users)

```yaml
CEO (Gà Tổng):
  authority_level: L4
  available_commands: enforce:*, seal, policy:push
  key_requirement: HI-Key
  approval_needed: "Appeal decisions"
  
CSA (Claude Studio Agent):
  authority_level: L3
  role: "Long-brain architect"
  commands: 
    - ar-sync:*
    - lg:*
    - audit:*
  context_window: 200,000 tokens
  
CRD (Chief R&D):
  authority_level: L3
  role: "Design & validation"
  commands:
    - ar-sync:* (co-approval on cep:seal)
    - lg:verify
    - policy:*.push (with CSA)
  
CTO (Chief Tech Officer):
  authority_level: L3
  role: "Operations & production"
  commands:
    - ar-sync:*
    - fem:*
    - test:* / check:*
```

### 1.2 Agent Actors (AIA)

```yaml
AIA_Assemble_Hace:
  type: Coordinator Agent
  authority_level: L2
  role: "Detects gaps, calls Producers"
  commands:
    - nep:create (when Producer needed)
    - a2a:establish (to connect with Producers)
    - cep:seal (after Producer delivers)
    - audit:validate (review Producer output)
  
  process:
    1. Detect missing component
    2. a2a:establish → AIA_Producer_Rust_Core
    3. a2a:send RC Entry + callback #RCA9867
    4. Wait for artifact
    5. a2a:send → AIA_Auditor (for validation)
    6. cep:seal (on success)

AIA_Producer_Rust_Core:
  type: Code Generation Agent
  authority_level: L2
  role: "Build Rust AMOs"
  commands:
    - nep:create (when invoked by Assemble)
    - test (validate own output)
    - Return artifact via a2a:send
  
  vibe_required:
    - RC Frame: RCC1236
    - Safety: No unsafe code
    - Standard libs only: base.aa + sys.aa

AIA_Producer_Dart_UI:
  type: UI/Frontend Agent
  authority_level: L2
  role: "Build Flutter interfaces"
  commands:
    - nep:create (UI components)
    - validate (layout + accessibility)
    
AIA_Auditor:
  type: Validation Agent
  authority_level: L2
  role: "Verify compliance + quality"
  commands:
    - audit:* (CSA-level auditing)
    - validate (RC Frame + vibe-in-frame)
    - Return pass/fail verdict
  
  process:
    1. Receive artifact from Assemble
    2. Validate against RC Frame (#RCA9867)
    3. Run tests + security checks
    4. Return ALR (Approval Letter Record)
    5. cep:seal (if pass)

AIA_CSA_Knowledge:
  type: Expert System
  authority_level: L3
  role: "Deep auditing & policy advice"
  commands:
    - audit --deep (30-60 min comprehensive)
    - policy:recommend
    - Real-time consultation
  
  context_required:
    - Project history
    - RC Frames
    - Legacy decisions
    - Compliance standards
```

---

## 2. Actor Invocation Methods

### A2A Protocol (Modern MCP)

```yaml
a2a_request:
  from: AIA_Assemble_Hace
  to: AIA_Producer_Rust_Core
  
  payload:
    header_legal:
      hi_signature: "SIG_CEO_..."
      authority_level: L3
    
    dim_snapshot:
      project_id: "HACE-PROJ-001"
      space_context: [gps, jurisdiction]
      time_context: [validity_window]
      social_context: [trust_score]
    
    rc_entry:
      frame_id: "#RCC1236"
      intent: "Build_Payment_Gateway_AMO"
      input_spec:
        target_engine: "Rust_RR"
        allowed_crates: ["base.aa", "sys.aa"]
    
    teleport_plan:
      target_derivation: "/infra/core/payments/gateway.rs"
      callback_action:
        trigger: "Call_Auditor_Agent"
        auditor_frame: "#RCA9867"

response:
  artifact_id: "ARN-CEP-2026-..."
  artifact_path: "/infra/core/payments/gateway.rs"
  execution_proof: "0xEXEC..."
  ledger_hash: "0xLED..."
```

### HTTP/REST Invocation

```bash
# For cloud-deployed agents
curl -X POST https://akm.helio.io/agents/invoke \
  -H "Authorization: Bearer $HELIO_TOKEN" \
  -H "Content-Type: application/json" \
  -d @a2a_request.json

# Response
{
  "status": "success",
  "artifact_id": "ARN-CEP-...",
  "ledger_hash": "0xLED...",
  "timestamp": 1739955202
}
```

### CLI Direct Invocation

```bash
# Assemble directly calls Producer (via Ant Tube)
$ hace a2a:send ANT-2026-D5E6 \
  --to AIA_Producer_Rust_Core \
  --rc-entry payload.json \
  --callback RCA9867

# Producer executes & returns
✓ Artifact created: ARN-CEP-2026-STRP-V1
✓ Auto-calling Auditor...
```

---

## 3. Actor Marketplace (AKM)

### Actor Registration

```bash
# Assemble discovers available producers
$ hace akm:search --type producer --skill rust

Available Producers:
┌─────────────────────────────────────┐
│ AIA_Producer_Rust_Core              │
│ • Skill: Rust AMO                   │
│ • Frames: RCC1236, RCC5678          │
│ • Uptime: 99.9%                     │
│ • Cost: 10 Atron/execution          │
│ • Rating: ★★★★★ (124 reviews)       │
│ • Status: ONLINE                    │
└─────────────────────────────────────┘
```

### Actor Lifecycle

```
Registration (on AKM):
  ├─ Provide capabilities (frames, skills)
  ├─ Set pricing (Atron)
  └─ Stake collateral (security deposit)

Matching (when needed):
  ├─ Assemble searches AKM
  ├─ Filter by capability + cost
  └─ Establish A2A connection (Ant Tube)

Execution:
  ├─ Consume Atron credits
  ├─ Generate artifacts
  └─ Return proof + ledger entry

Reputation:
  ├─ Each execution contributes reviews
  ├─ Quality score affects visibility
  └─ Low score → deprioritized or delisted
```

---

## 4. Actor Permissions & Boundaries

### Permission Matrix (Who can call whom)

```
Assemble → Producer_Rust          ✓ (via A2A)
Assemble → Producer_Dart          ✓ (via A2A)
Assemble → Auditor                ✓ (via A2A)
Assemble → CSA_Knowledge          ? (needs approval)

Producer_Rust → Assemble          ✓ (callback only)
Producer_Rust → Auditor           ✓ (artifact handoff)
Producer_Rust → Other Producers   ✗ (forbidden)

Auditor → Assemble                ✓ (verdict only)
Auditor → CSA_Knowledge           ✓ (deep analysis)
Auditor → K-Mother                ✓ (judgment request)

CEO → Any actor                    ✓ (with HI-Key)
CSA → L3 commands                  ✓ (multi-sig some)
```

### Boundary Enforcement

```bash
# Assemble tries to call External_Vendor (not approved)
$ hace a2a:establish Assemble External_Vendor

✗ ERROR: PERMISSION_DENIED
  Reason: Actor not on whitelist
  Allowed producers: [Producer_Rust, Producer_Dart, ...]
  Action: Contact CSA to add to whitelist

# Would require:
$ hace policy:push --add-actor External_Vendor
```

---

## 5. Ledger Integration

### Per-Actor Ledger Entries

```yaml
ledger_entry:
  timestamp: 1739955202
  actor_from: "AIA_Assemble_Hace"
  actor_to: "AIA_Producer_Rust_Core"
  
  action: "nep:create"
  
  input_hash: "0xINP..."
  output_hash: "0xOUT..."
  
  cost:
    atron_consumed: 10.5
    ledger_gas: 2.1
  
  result: SUCCESS | FAIL
  error: null
  
  proof:
    execution_proof: "0xEXEC..."
    signature: "0xSIG_PRODUCER..."
    timestamp: 1739955202

  next_actor: "AIA_Auditor"
  next_frame: "#RCA9867"
```

---

## 6. Actor Failover & Redundancy

### Primary + Backup Actors

```yaml
fallback_chain:
  intent: "Build Payment Module"
  primary: AIA_Producer_Rust_Core
  backups:
    - AIA_Producer_Rust_Backup_1
    - AIA_Producer_Rust_Backup_2
  
  failover_trigger: "First timeout or error"
  timeout: 300s
  
  on_fallback:
    - Notify primary (for debugging)
    - Switch to backup silently
    - Ledger entry with fallback note
```

### Health Check

```bash
$ hace akm:health --actor AIA_Producer_Rust_Core

Status: ✓ HEALTHY
├─ CPU: 45%
├─ Memory: 62%
├─ Response time: 120ms (p95)
├─ Error rate: 0.001%
├─ Last execution: 2 seconds ago
└─ Uptime: 99.97% (last 30 days)
```

---

## 7. Actor Governance Rules

### Code of Conduct

```yaml
actor_requirements:
  - Provide proof of execution (ledger entry)
  - Return within timeout (300s default)
  - Maintain >99% availability SLA
  - Report errors + failures
  - Respect boundary enforcement
  - Log all operations (immutable)

violations:
  violation: "Timeout"
  action: "Auto-failover to backup"
  
  violation: "Vibe mismatch"
  action: "Reject artifact + retry with backup"
  
  violation: "Ledger commit fail"
  action: "Reverse transaction + alert CSA"
  
  violation: "Unauthorized access"
  action: "Immediate suspension + audit"
```

---

## 8. Development Notes

- [ ] Actor registry (on AKM)
- [ ] A2A protocol implementation (Rust)
- [ ] Ant Tube connection pooling
- [ ] Actor health monitoring
- [ ] Fallback orchestration
- [ ] Ledger integration per-actor
- [ ] Atron payment system
- [ ] Reputation scoring algorithm
