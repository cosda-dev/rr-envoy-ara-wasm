# CRITICAL PATH
## P0 → P3 Roadmap + Blockers + Gate Conditions

```yaml
header:
  id: RC://csa.infra.critical-path.v1
  intent: EXECUTE_LOGIC
  status: DRAFT
  locale: vi-85
  version: "1.0.0"
  author: "CSA"
  created: "2025-03-04"
```

---

## ⛔ BLOCKERS HIỆN TẠI

### Blocker 1 — P0 Constitutional Vacuum
Ba CLO này **chưa tồn tại**, toàn bộ hệ thống thiếu nền tảng phân xử xung đột:

```
constitution/p0-foundation/
├── override-precedence-law.clo    ⚠️ MISSING — Law of Laws
├── authority-boundary-law.clo     ⚠️ MISSING — AS/TI/PI boundary
└── seal-integrity-law.clo         ⚠️ MISSING — Hash anchoring law
```

**Hậu quả nếu không có:**
- Không có cơ chế phân xử khi constitution/engine/spec xung đột
- Không thể enable T3C/Hace
- CLO Loader thiếu constitutional wrapper

---

### Blocker 2 — rc-core Phase 2 (Big-4 Macros)
```
rc-core/rc-macros/  ← EMPTY
  #[seal]            MISSING — blocks UEPA Phase 3
  #[reality_entity]  MISSING — blocks entity declarations
  #[enforce]         MISSING — blocks compile-time enforcement
  #[flow]            MISSING (P2)
```

**Hậu quả nếu không có:**
- Tất cả NEP/CEP phải manually implement traits
- Không có compile-time enforcement
- UEPA Phase 3 (Fabrication) bị chặn
- KIP Folder v1.1.0 không fully operational

---

### Blocker 3 — Protocol Missing (P1)
```
protocol/critical/
├── amo-loader-protocol.clo        ⚠️ MISSING — AMO bootstrap
└── registry-freeze-protocol.clo   ⚠️ MISSING — T3C gate control
```

---

### Blocker 4 — Refine Layer No E2E Test
6 refine modules đang develop isolated, không có end-to-end scenario test.
Latency budget chưa được validate.

---

## 🗺️ CRITICAL PATH PHASES

### Phase 0: Constitutional Foundation (P0 — Ngay lập tức)

```yaml
phase_0:
  goal: "Thiết lập nền tảng hiến pháp bất biến"
  owner: "CSA + CRD"
  deadline: "Sprint 1"
  
  step_1:
    action: "Biên soạn override-precedence-law.clo"
    path: "constitution/p0-foundation/"
    depends: []
    blocks_unlock:
      - "ALL_DOMAIN conflict resolution"
      - "CLO Loader constitutional wrapper"
    content_required:
      - "Priority ordering: constitution > rule > engine > spec > blueprint"
      - "Conflict resolution algorithm"
      - "Veto rights of AS authority"

  step_2:
    action: "Biên soạn authority-boundary-law.clo"
    path: "constitution/p0-foundation/"
    depends: ["override-precedence-law.clo"]
    blocks_unlock:
      - "engine-authority-map refactoring"
      - "particle-authority-boundary creation"
    content_required:
      - "AS domain: constitution/ + rule/security/"
      - "TI domain: engine/ + protocol/ + spec/ + refine/"
      - "PI domain: blueprint/ + term/ + deployment/"
      - "HI domain: Ultimate override (CEO)"
      - "No cross-domain authority merge rule"

  step_3:
    action: "Biên soạn seal-integrity-law.clo"
    path: "constitution/p0-foundation/"
    depends: ["override-precedence-law.clo"]
    blocks_unlock:
      - "AMO loader (amo-loader-protocol)"
      - "T3C enable gate"
    content_required:
      - "LOCKED status → cannot downgrade"
      - "Hash standard declaration"
      - "Seal lifecycle: DRAFT → LOCKED → SEALED → IMMUTABLE"
      - "Violation response: REJECT + ALERT"
```

---

### Phase 1: Implementation Layer (P1 — Sprint 1-2)

```yaml
phase_1:
  goal: "Triển khai cơ chế thực thi"

  step_4:
    action: "Implement #[seal] macro trong rc-core Phase 2"
    path: "T:/aa/infra/core/rc-core/rc-macros/"
    depends: ["seal-integrity-law.clo"]
    priority: "HIGHEST trong rc-core Phase 2"
    rationale: "Blocks UEPA Phase 3 (CEP Fabrication)"
    parallel_with: ["step_5"]

  step_5:
    action: "Tạo amo-loader-protocol.clo"
    path: "protocol/critical/"
    depends: ["seal-integrity-law.clo"]
    rationale: "Bootstrap AMO với integrity check, tách từ spec domain"

  step_6:
    action: "Implement #[reality_entity] + #[enforce] macros"
    path: "T:/aa/infra/core/rc-core/rc-macros/"
    depends: ["authority-boundary-law.clo","step_4"]
    parallel_with: ["step_7"]

  step_7:
    action: "Tạo registry-freeze-protocol.clo"
    path: "protocol/critical/"
    depends: ["seal-integrity-law.clo","deterministic-build-rule.clo"]
    rationale: "Gate control trước T3C/Hace enable"

  step_8:
    action: "Tạo deterministic-build-rule.clo"
    path: "rule/critical/"
    depends: ["override-precedence-law.clo"]
    rationale: "Build-time determinism cho macro/RFN/namespace"

  step_9:
    action: "Refactor engine-authority-map.clo"
    path: "engine/mapping/"
    depends: ["authority-boundary-law.clo"]
    rationale: "Tách phần 'law' sang authority-boundary-law (constitution), giữ implementation"

  step_10:
    action: "Refine Layer E2E Integration Test"
    path: "T:/aa/infra/refine/"
    depends: ["#[seal] macro"]
    deliverable: "PoC ArAction end-to-end: intent → LIP → KIP → NEP → CEP → execute → REP"
    latency_targets:
      hace_to: "<1ms"
      wasm32: "<5ms cold / <0.5ms warm"
      hasi_v1: "<0.1ms/call"
      hace_io: "<2ms"
      hacetral: "ASYNC only"
```

---

### Phase 2: Completion (P2 — Sprint 3-4)

```yaml
phase_2:
  goal: "Hoàn thiện + harden hệ thống"
  parallel_tasks:

    rosa_phase2:
      - "rosa_ontology.ail"
      - "rosa_economic_model.ail"
      - "rose_metering.ail"
      - "rose_settlement_engine.ail"

    missing_clo:
      - "engine/particle/particle-authority-boundary.clo"
      - "term/glossary/ros-glossary.clo"
      - "term/glossary/era-5-glossaries.clo"

    rc_core_flow:
      - "Implement #[flow] macro (deferred from Phase 1)"

    ha_soul_hardening:
      - "Local FEH vault (software HSM)"
      - "Entropy monitor deployment (3% threshold)"
      - "Sensitive vs Non-sensitive KIP criteria definition"

    feh_standard:
      action: "Tạo feh-computation-standard.ail"
      content:
        - "BLAKE3 = runtime FEH (performance + security)"
        - "SHA256 = AIL embedding hash (tool compatibility)"
        - "Tài liệu hóa: FEH ≠ Embedding Hash"

    avs_integration:
      action: "Tạo avs-nkc-integration-spec.ail"
      mapping:
        - "avs/APE → NKC Phase D (RmbGate bind)"
        - "avs/ARE → Phase E (ReconcileGate)"
        - "avs/sHook → HookRegistry HOOK_PRE/POST_EXEC"
        - "avs/HRH → EvidenceDispatch consumer"

    engine_facade:
      action: "Tạo engine-facade-registry.ail"
      content:
        - "17 Mother Engines với public_traits[], forbidden_imports[]"
        - "Reality Veil contract enforcement"
        - "CI/CD linter rule"
```

---

### Phase 3: Strategic (P3 — Future)

```yaml
phase_3:
  goal: "Chiến lược dài hạn"
  
  msvp:
    name: "Minimum Sovereign Viable Product"
    goal: "1 CEP sealed + deployed + executed + evidence-recorded complete"
    minimal_stack:
      - "ros-dna-core v1.2.0"
      - "rc-core Phase 1 + #[seal]"
      - "NKC 1.5.0 single-core"
      - "DAGE 0.2.0"
      - "hace_to + hacetime"
      - "Local file HO/HA"
      - "hace CLI"
    excluded:
      - "AVS surface"
      - "Multi-AO consensus"
      - "hacetral/Mistral (use Claude API)"
      - "PI/EG/AO spaces"
      - "Poly Ledger distributed"
    success_criteria: "HI intent → LIP → KIP → NEP → CEP sealed → teleport HA → execute ARE → REP → hace audit PASS"
    timeline: "4-6 weeks"

  constitution_future:
    - "era-4-migration-law.clo  P3"
    - "apa-inheritance-law.clo  P3"

  rosa_phase3_4:
    - "rosa_governance_logic.ail"
    - "rose_hooks_spec.ail"
    - "rose_abi_surface.ail"
    - "rose_rust_blueprint.ail"
    - "rosa_legal_model.ail"

  ha_soul_phase_c:
    - "HSM hardware (YubiHSM2)"
    - "Physical RR module"
    - "Offline execution capability"

  hace_doctor:
    command: "hace doctor"
    checks:
      - "FEH consistency (SHA256 all ha://d/cache/)"
      - "Seal validity (verify seal.sig all active CEP)"
      - "14 Pillar completeness per NEP"
      - "NKC stuck phases"
      - "CAFE 4-pillar operational"
      - "Canon-First alignment"
    output: "JSON + human-readable, exit 0/1/2"
```

---

## 🚦 T3C ENABLE GATE CHECKLIST

```
Trước khi enable T3C/Hace, ALL phải LOCKED:

[ ] override-precedence-law.clo     P0 MISSING
[ ] authority-boundary-law.clo      P0 MISSING
[ ] seal-integrity-law.clo          P0 MISSING
[ ] registry-freeze-protocol.clo    P1 MISSING
[ ] deterministic-build-rule.clo    P1 MISSING
[ ] rc-core #[seal] macro           P1 NOT IMPLEMENTED

Risk if bypassed:
  → Loader override vulnerability
  → Macro privilege escalation
  → Spec domain authority violation
  → No compile-time enforcement for CEP/NEP
```

---

## ⚡ ACTION SEQUENCE (Sprint Plan)

```yaml
sprint_1:
  - "BLOCKER 1: Draft override-precedence-law.clo [CSA+CRD]"
  - "BLOCKER 1: Draft authority-boundary-law.clo [CSA+CRD]"
  - "BLOCKER 1: Draft seal-integrity-law.clo [CSA+CRD]"
  - "BLOCKER 2: Implement #[seal] macro [Dev]"
  - "BLOCKER 3: Draft amo-loader-protocol.clo [CSA]"

sprint_2:
  - "BLOCKER 2: Implement #[reality_entity] + #[enforce] macros [Dev]"
  - "BLOCKER 3: Draft registry-freeze-protocol.clo [CSA]"
  - "Draft deterministic-build-rule.clo [CSA]"
  - "Refactor engine-authority-map.clo [Dev]"

sprint_3:
  - "Refine Layer E2E integration test [Dev+CSA]"
  - "Ha-Soul Phase B roadmap definition [HI+CSA]"
  - "Draft avs-nkc-integration-spec.ail [CSA]"
  - "Draft feh-computation-standard.ail [CSA]"

month_2:
  - "Deploy local FEH vault (software HSM) [Dev]"
  - "Implement #[flow] macro [Dev]"
  - "Draft engine-facade-registry.ail [CSA]"
  - "Rosa Phase 2 artifacts [CSA]"
```

---

*CSA — Draft v1.0.0 — Awaiting HI review*
