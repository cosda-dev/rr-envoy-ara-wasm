# INTEGRATION MATRIX
## Ma trận tích hợp giữa các subsystem

```yaml
header:
  id: RC://csa.infra.integration-matrix.v1
  intent: DECLARE_SCHEMA
  status: DRAFT
  locale: vi-85
  version: "1.0.0"
  author: "CSA"
  created: "2025-03-04"
```

---

## MA TRẬN TÍCH HỢP

### Vertical Trust Spine (Trục chính)

```
AID
 ↓  identity verification
ACM  (Authority Control Module)
 ↓  policy check
SRM  (Schema Registry Module)
 ↓  schema validation
DAGE  (DAG Evidence Graph)
 ↓  evidence collection
Loader Verify  (Royal verification gate)
 ↓  integrity check
Seal Produce  (Royal signature production)
```

---

### Subsystem Integration Map

```yaml
integrations:

  # ─────────────────────────────────────
  # NKC ↔ DAGE
  # ─────────────────────────────────────
  nkc_dage:
    from: "NKC"
    to: "DAGE"
    relationship: "NKC = Judicial orchestrator, DAGE = Math substrate"
    data_flow:
      nkc_to_dage: "ArAction topology → DAG build"
      dage_to_nkc: "Canonical flow hash + schedule + evidence"
    status: "INTEGRATED (skeleton)"
    risk: "MEDIUM — DAGE production impl pending"

  # ─────────────────────────────────────
  # NKC ↔ RCOE
  # ─────────────────────────────────────
  nkc_rcoe:
    from: "NKC Phase B"
    to: "RCOE"
    relationship: "NKC requests authority validation"
    data_flow:
      nkc_to_rcoe: "ArAction + caller AID → policy eval request"
      rcoe_to_nkc: "AccessTicket (Allow/Deny/RequireAction)"
    status: "IN_PROGRESS"
    risk: "MEDIUM"

  # ─────────────────────────────────────
  # NKC ↔ rc-core
  # ─────────────────────────────────────
  nkc_rc_core:
    from: "NKC"
    to: "rc-core"
    relationship: "NKC enforces constitutional macros"
    data_flow:
      entities: "All ArAction entities must satisfy #[reality_entity] trait"
      enforcement: "Phase A3 — Constitution check"
    status: "BLOCKED — rc-core Phase 2 missing"
    risk: "HIGH — blocks constitutional enforcement"

  # ─────────────────────────────────────
  # NKC ↔ Refine Layer
  # ─────────────────────────────────────
  nkc_refine:
    from: "NKC Phase D-E"
    to: "hacetime + hasi_v1"
    relationship: "NKC deploys sandbox, monitors execution"
    data_flow:
      phase_d: "RmbGate → prepare WASM context"
      phase_e: "Deploy to hacetime → execute → collect REP"
    status: "IN_PROGRESS — no E2E test"
    risk: "HIGH — no end-to-end validation"
    latency_chain:
      hace_to: "<1ms"
      wasm32_cold: "<5ms"
      hasi_v1: "<0.1ms/call"

  # ─────────────────────────────────────
  # rc-core ↔ ros-dna-core
  # ─────────────────────────────────────
  rc_core_dna:
    from: "rc-core macros"
    to: "ros-dna-core (14 Pillars)"
    relationship: "rc-core enforces Pillar compliance"
    data_flow:
      compile_time: "#[derive(AcmePillars)] validates DnaLayout"
      fabrication: "UEPA Phase 3 — DnaLayout::is_valid_nep() gate"
      load_time: "ARE pre-execution DnaLayout check"
    status: "PARTIAL — AcmePillars macro exists, Big-4 pending"
    risk: "HIGH"

  # ─────────────────────────────────────
  # UEPA Pipeline Integration
  # ─────────────────────────────────────
  uepa_pipeline:
    phases:
      refinement:
        id: "Phase 1"
        duration: "48h"
        ai_ratio: "80% AI + 20% HI"
        output: "LIP"
        systems: ["TI Space","Cognitive Layer (L2)"]

      crystallization:
        id: "Phase 2"
        duration: "24h"
        ai_ratio: "70% AI + 30% HI"
        output: "KIP"
        systems: ["TI Space"]

      fabrication:
        id: "Phase 3"
        duration: "24h"
        output: "NEP → CEP"
        status: "BLOCKED by rc-core #[seal]"
        systems: ["FEPE-S (local only)","HA Space","rc-core #[seal]"]

      assembly:
        id: "Phase 4"
        latency: "<500ms"
        output: "CEP execution"
        systems: ["NKC A→E pipeline","hacetime","hasi_v1"]

      evolution:
        id: "Phase 5"
        duration: "90+ days"
        output: "REP → VAP → FOSSIL"
        systems: ["DAGE evidence","poly-ledger","royal-core"]

  # ─────────────────────────────────────
  # Rosa ↔ ROS Core
  # ─────────────────────────────────────
  rosa_ros:
    from: "Rosa (rosa subsystem)"
    to: "ROS Core"
    relationships:
      rosa_hace:
        direction: "Hace → Rosa delegation"
        type: "Authority delegation"

      rosa_poly_ledger:
        direction: "Rosa → Poly-Ledger"
        type: "State anchoring (all transitions hashed + sealed)"

      rosa_amo:
        direction: "Rosa artifacts → AMO"
        type: "Module packaging"
        format: "rose-engine.sio bundle"

      rose_nkc:
        direction: "Rose transactions → NKC"
        type: "Transaction validation via k.mother pipeline"
        status: "UNDEFINED — needs avs-nkc-integration-spec.ail"

  # ─────────────────────────────────────
  # AVS ↔ NKC (Undefined — Gap)
  # ─────────────────────────────────────
  avs_nkc:
    status: "⚠️ UNDEFINED — Critical Gap"
    specs_exist: "3 spec files v1.0 (as-space, avs-ape-are, avs-shook-hrh)"
    missing_integration:
      ape_nkc: "avs/APE → NKC Phase D (RmbGate) — undefined"
      are_nkc: "avs/ARE → NKC Phase E (ReconcileGate) — undefined"
      shook_hooks: "avs/sHook → NKC HookRegistry — undefined"
      hrh_evidence: "avs/HRH → DAGE EvidenceDispatch — undefined"
    deliverable_needed: "avs-nkc-integration-spec.ail"
    risk: "HIGH"

  # ─────────────────────────────────────
  # Bridge ↔ NKC
  # ─────────────────────────────────────
  bridge_nkc:
    from: "Bridge (Zeus, Dart)"
    to: "NKC"
    relationship: "View-only facade, zero authority"
    data_flow:
      allowed: "ZeusFacade.call_nkc_facade()"
      forbidden: ["create_aid","write_sdm","load_amo","bypass_auth_gate"]
    status: "PHASE_1_ACTIVE (Dart)"
    risk: "LOW (doctrine enforced)"

  # ─────────────────────────────────────
  # Ha-Soul ↔ Cloud (Sovereignty Boundary)
  # ─────────────────────────────────────
  ha_soul_cloud:
    principle: "Cloud = Memory, Local = Will, Seal = Authority"

    cloud_allowed:
      - "Canon storage (Git Mirror)"
      - "AIA analysis (TI Space)"
      - "Evidence aggregation (read)"
      - "LIP/KIP AI assistance"

    local_only:
      - "FEPE-S seal generation"
      - "CEP crystallization (RR)"
      - "k.mother judgment (14-step)"
      - "FEH verification + signing"

    current_gaps:
      - "Local FEH vault: software-only (no HSM)"
      - "FEPE-S: no TEE backing"
      - "Entropy monitor: not deployed"
    risk: "HIGH — sovereignty gap"

  # ─────────────────────────────────────
  # Hash Standard Inconsistency
  # ─────────────────────────────────────
  feh_hash_conflict:
    status: "⚠️ INCONSISTENCY — Time Bomb"
    runtime_feh:
      standard: "BLAKE3"
      location: "ros-dna-core/feh.rs"
    ail_embedding:
      standard: "SHA256"
      location: "alliance-intent-language-rules.ail + rc-core + AIL docs"
    impact: "Manual verification failure: SHA256 tool ≠ BLAKE3 runtime hash"
    resolution: "feh-computation-standard.ail — document FEH ≠ Embedding Hash"
    risk: "MEDIUM — silent inconsistency"
```

---

## DEPENDENCY GRAPH (Text)

```
[Constitution P0] ─────────────────────────────────────────────────────┐
  override-precedence-law  → unlocks all domain conflict resolution     │
  authority-boundary-law   → unlocks engine-authority-map refactoring   │
  seal-integrity-law       → unlocks AMO Loader + T3C Gate             │
                                                                        ↓
[rc-core Phase 2]                                                [protocol/critical]
  #[seal]        → unlocks UEPA Phase 3                   amo-loader-protocol
  #[reality_entity]                                        registry-freeze-protocol
  #[enforce]
       ↓
[NKC + DAGE + RCOE]  ←→  [Refine: HASI+hacetime+hace_to]
       ↓
[E2E ArAction Test]  (PoC MSVP)
       ↓
[T3C Enable Gate]  ← ALL P0+P1 must be LOCKED
       ↓
[Production]
```

---

## INTEGRATION RISK SUMMARY

```yaml
risk_summary:
  CRITICAL:
    - "P0 CLO missing → no conflict resolution, no T3C"
    - "rc-core Phase 2 missing → no compile-time enforcement"
    - "No E2E test → unknown production readiness"

  HIGH:
    - "AVS↔NKC integration undefined"
    - "Ha-Soul sovereignty gap (no HSM)"
    - "UEPA Phase 3 blocked"

  MEDIUM:
    - "DAGE skeleton only (not production)"
    - "FEH hash inconsistency (BLAKE3 vs SHA256)"
    - "Bridge Phase 2-3 not started"
    - "Rosa Phase 2-3 pending"

  LOW:
    - "Bridge doctrine enforced (view-only)"
    - "ros-dna-core stable"
    - "Canon foundation ready"
```

---

*CSA — Draft v1.0.0 — Awaiting HI review*
