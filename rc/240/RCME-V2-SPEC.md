---
# RC://engine.rcme.v2.spec — RCME v2 Full Specification
# Multi-Domain Deterministic Rule Orchestrator

```yaml
header:
  id: "RC://engine.rcme.v2.spec"
  intent: DECLARE_SCHEMA
  status: CANONICAL
  version: "2.0.0"
  supersedes: "RC://engine.rcme.v1.spec"
  locale: vi-85
  i18n_ready:
    zh: true
    ar: true
    fr: true
  layer: Engine
  depends_on:
    - "RC://model.rc.root.v1.1"
    - "RC://model.rc.capability-matrix.v1.1"
  amendments_from_audit:
    - "E1: Execution order algorithm defined (topological sort)"
    - "E2: Partial failure model specified"
    - "E3: Branch state isolation model"
    - "E4: RCME v1 → v2 migration path"
    - "E5: Authority projection formal definition"
    - "E6: Composite energy model"
    - "E7: Composite evidence structure"
```

---

## I. RCME v2 — Định Nghĩa và Scope

<!-- i18n:vi -->
**RCME v2 (Rule Contract Macro Engine version 2)** là orchestration engine điều phối thực thi multi-branch RC composite theo nguyên tắc deterministic, authority-governed, và evidence-sealed.

Khác với RCME v1 (single-branch), RCME v2 là **Multi-Domain Deterministic Rule Orchestrator** — có khả năng resolve, order, execute, và seal N RC branches như một composite operation.
<!-- /i18n:vi -->

<!-- i18n:placeholder:zh -->
<!-- RCME v2 是多域确定性规则编排器 -->
<!-- /i18n:placeholder:zh -->

<!-- i18n:placeholder:ar -->
<!-- RCME v2 هو منسق قواعد حتمي متعدد المجالات -->
<!-- /i18n:placeholder:ar -->

<!-- i18n:placeholder:fr -->
<!-- RCME v2 est l'orchestrateur déterministe de règles multi-domaines -->
<!-- /i18n:placeholder:fr -->

```yaml
rcme_v2_identity:
  tagline: "Multi-Domain Deterministic Rule Orchestrator"
  
  vs_rcme_v1:
    v1: "Single-branch RC executor"
    v2: "Multi-branch composite RC orchestrator"
    backward_compatible: true   # V2 executes V1-style single-branch RCs
  
  core_responsibilities:
    - "Load và validate RC artifacts (multi-branch)"
    - "Build RC dependency graph"
    - "Topological sort → deterministic execution order"
    - "Resolve dimension conflicts"
    - "Execute branches với isolation"
    - "Handle partial failures với compensation"
    - "Seal composite evidence"
    - "Emit to Poly Ledger"
```

---

## II. RCME v2 Core Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│  RCME v2 KERNEL (Trusted — formally verified target)           │
│                                                                  │
│  ┌─────────────┐  ┌──────────────┐  ┌─────────────────────┐   │
│  │ RC Loader   │  │ Seal Verifier│  │ Authority Resolver  │   │
│  │ (CBOR)      │  │ (Ed25519/    │  │ (Lineage + Mask)    │   │
│  │             │  │  ML-DSA)     │  │                     │   │
│  └──────┬──────┘  └──────┬───────┘  └──────────┬──────────┘   │
│         └────────────────┼──────────────────────┘             │
│                          ▼                                      │
│  ┌───────────────────────────────────────────────────────────┐ │
│  │           RC DEPENDENCY GRAPH ENGINE                      │ │
│  │  DAG Builder → Cycle Detector → Topological Sorter        │ │
│  └───────────────────────────────┬───────────────────────────┘ │
│                                  ▼                              │
│  ┌───────────────────────────────────────────────────────────┐ │
│  │          COMPOSITE EXECUTION COORDINATOR                  │ │
│  │  Branch Isolator │ Conflict Resolver │ Failure Handler    │ │
│  └───────────────────────────────┬───────────────────────────┘ │
│                                  ▼                              │
│  ┌───────────────────────────────────────────────────────────┐ │
│  │              RCVM DISPATCHER (per branch)                 │ │
│  │         [Wasmtime + custom fuel metering]                 │ │
│  └───────────────────────────────┬───────────────────────────┘ │
│                                  ▼                              │
│  ┌───────────────────────────────────────────────────────────┐ │
│  │              EVIDENCE SEALER + POLY LEDGER WRITER         │ │
│  └───────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────────┘
```

---

## III. Feature Specifications

### III.1 Multi-Branch Resolver

```yaml
feature_branch_resolver:
  name: branch_resolver
  
  capabilities:
    load_multiple_rc_domains:
      input: "List<RCRef> — hash references"
      output: "List<LoadedRC> với validated seal và content"
      failure: "Any invalid seal → abort entire composite load"
    
    enforce_dimension_boundaries:
      check: "Mỗi branch chỉ operate trong declared dimensions"
      enforcement: "RCME verify trước execution"
    
    detect_cross_branch_conflict:
      algorithm: "Pre-execution conflict scan"
      output: "ConflictMap: {(branch_i, branch_j): conflict_type}"
      resolution: "Apply dimension_conflict_resolution rules"
    
    resolve_dependencies:
      check_mandatory: "Tất cả MANDATORY deps phải present và loaded"
      check_optional: "RECOMMENDED deps warn nếu missing"
      on_mandatory_missing: "ABORTED(INVARIANT_VIOLATED)"
  
  implementation_note:
    vi: "Branch resolver chạy trong TEE — output là sealed LoadedRC set"
```

### III.2 RC Dependency Graph Engine

```yaml
feature_dependency_graph:
  name: rc_dependency_graph
  
  dag_construction:
    input: "Set<LoadedRC>"
    output: "DirectedAcyclicGraph<RC>"
    
    edge_definition:
      type: DEPENDENCY
      from: dependent_branch
      to: required_branch
      label: MANDATORY | RECOMMENDED
  
  cycle_detection:
    algorithm: "Kahn's algorithm (O(V+E))"
    on_cycle_detected: "ABORTED(INVARIANT_VIOLATED) — circular dependency forbidden"
    rationale: "Cycle = deadlock risk + non-deterministic resolution"
  
  topological_sort:
    algorithm: "Kahn's algorithm với deterministic tiebreaker"
    tiebreaker:
      primary: "dimension_precedence_order (lower index = execute later)"
      secondary: "rc_id lexicographic order"
    output: "Ordered<List<RC>> — deterministic execution sequence"
    
    parallel_groups:
      definition: "Branches không có dependency path giữa nhau → parallel group"
      execution: "All in parallel group execute concurrently"
      merge_point: "Wait ALL parallel before proceeding to dependents"
    
    example: |
      dependency_graph:
        RC_IDENTITY: []
        RC_AUTH:     [RC_IDENTITY]
        RC_RUNTIME:  []
        RC_GOV:      [RC_AUTH]
        RC_EXEC:     [RC_GOV, RC_RUNTIME]
        RC_ECON:     [RC_EXEC, RC_AUTH]
        RC_AUDIT:    [RC_EXEC, RC_ECON]
      
      execution_plan:
        parallel_0: [RC_IDENTITY, RC_RUNTIME]
        sequential_1: [RC_AUTH]       # after RC_IDENTITY
        sequential_2: [RC_GOV]        # after RC_AUTH
        sequential_3: [RC_EXEC]       # after RC_GOV + RC_RUNTIME
        parallel_4: [RC_ECON, RC_AUDIT]  # independent, after RC_EXEC
```

### III.3 Dimension-Aware Authority Engine

```yaml
feature_dimension_authority:
  name: dimension_authority_matrix
  
  authority_projection:
    formal_definition: |
      projection(authority_mask, dimension) =
        { scope ∈ authority_mask.scopes | scope ∈ dimension_scope_map[dimension] }
    
    dimension_scope_map:
      governance:   [produce, endorse, revoke]
      execution:    [execute, produce]
      economy:      [execute, endorse]
      authority:    [delegate, revoke, endorse]
      identity:     [produce, endorse, revoke]
      runtime:      [execute]
      data:         [read, produce]
      network:      [execute, federate]
      hardware:     [execute, endorse]
      versioning:   [produce, endorse]
      audit:        [read, endorse]
      compensation: [execute, produce]
  
  escalation_detection:
    check: "∀ branch: branch.authority_mask ⊆ composite.authority_mask"
    on_violation: "ABORTED(AUTHORITY_DENIED)"
    vi: "Branch không thể có authority cao hơn composite authority"
  
  cross_dimension_block:
    check: "∀ action in branch: action.scope ∈ projection(mask, branch.dimension)"
    on_violation: "ABORTED(AUTHORITY_DENIED)"
```

### III.4 Composite RC Execution Mode — FULL SPEC

```yaml
feature_composite_execution:
  name: composite_rc_execution
  
  pre_execution_phase:
    step_1: "Load tất cả branch RCs — verify seals"
    step_2: "Build dependency graph"
    step_3: "Detect cycles — abort nếu có"
    step_4: "Topological sort"
    step_5: "Conflict scan — apply resolution rules"
    step_6: "Allocate composite energy"
    step_7: "Compute composite authority (intersection)"
  
  execution_phase:
    for_each_execution_group:
      parallel_group:
        launch: "Launch branches trong group đồng thời"
        isolation: "Mỗi branch có isolated RCVM instance"
        communication: "Output của branch N → sealed, injected vào dependent branches"
        energy: "Mỗi branch có allocated energy slice"
        wait: "Wait ALL branches trong group trước khi proceed"
      
      sequential_group:
        launch: "Launch branch sau khi tất cả dependencies complete"
        input_binding: "Inject sealed outputs của dependencies"
  
  branch_output_binding:
    mechanism: "oracle_bound injection"
    steps:
      1: "Branch A produces output"
      2: "RCME seals output: sealed_output = Sign(hash(output), rcme_key)"
      3: "sealed_output injected vào Branch B input qua RC-K boundary"
      4: "Branch B nhận sealed oracle input — không phải raw data"
    
    rationale: >
      Branch không có direct knowledge của branch khác.
      Communication qua sealed oracle — tương tự RC-K oracle pattern.
  
  branch_state_isolation:
    rule: "Branches không share internal state"
    enforcement: "Separate RCVM instance per branch"
    shared_only:
      - "composite_rc_id (read-only)"
      - "composite_authority_mask (read-only ceiling)"
      - "execution_epoch (read-only)"
    
  output_merge:
    method: "Deterministic merge theo execution order"
    merge_algorithm:
      step_1: "Collect outputs từ tất cả branches trong topological order"
      step_2: "Apply conflict resolution nếu outputs contradict"
      step_3: "Compute unified_output_hash = BLAKE3(sorted(branch_output_hashes))"
```

### III.5 Partial Failure Model

```yaml
feature_partial_failure:
  name: partial_failure_handler
  
  default_policy: ALL_OR_NOTHING
  
  on_branch_failure:
    detection: "RCVM exit_code ≠ 0 OR branch ABORTED"
    
    immediate_actions:
      1: "Mark failed branch: ABORTED(abort_reason)"
      2: "Emit branch abort evidence → Poly Ledger (append-only, không xóa)"
      3: "Cancel pending parallel branches trong same group (nếu applicable)"
      4: "Begin compensating backward"
    
    compensating_backward:
      order: "Reverse execution order"
      for_each_completed_branch:
        check: "Has compensation defined? (via RC.SAGA if present)"
        if_has_compensation: "Execute compensation RC branch"
        if_no_compensation: "Emit CANNOT_COMPENSATE evidence"
      
      poly_ledger_semantics:
        completed_branch_evidence: "IS written — append-only, không xóa"
        composite_state_change: "NOT applied — compensated"
        record_format: "branch_N: COMPLETED + COMPENSATED"
        net_state: "As-if nothing happened"
    
    composite_result:
      status: "ABORTED(PARTIAL_FAILURE)"
      abort_detail:
        failed_branch: rc_id
        abort_reason: AbortReason
        completed_and_compensated: [rc_ids]
        could_not_compensate: [rc_ids]  # Evidence emitted
    
    exception_rc_audit:
      rule: "RC.AUDIT failure không abort composite"
      behavior: "Log failure, continue, emit RC_AUDIT_WARN evidence"
  
  saga_integration:
    when_present: "RC.SAGA định nghĩa compensation actions explicitly"
    when_absent: "RCME attempt best-effort compensation"
    recommended: "High-value composite operations nên có RC.SAGA"
```

### III.6 Composite Energy Model

```yaml
feature_composite_energy:
  name: composite_energy_model
  
  composite_budget:
    source: "declared_in_composite_rc_yaml.energy_limit"
    type: "AEP (Authority Energy Power)"
  
  branch_allocation:
    requirement: MANDATORY
    field: "per_branch_energy_limit in composite rc_yaml"
    constraint: |
      sum(branch_energy_limits) + rcme_overhead_reserve ≤ composite_limit
    rcme_overhead_reserve: "5% của composite_limit"
  
  runtime_tracking:
    per_branch: "RCVM fuel counter per branch instance"
    composite: "Sum of branch_energy_used + rcme_overhead"
    enforcement: "Branch ABORTED(ENERGY_EXHAUSTED) khi vượt branch limit"
  
  surplus_handling:
    policy: RETURN_TO_COMPOSITE_POOL
    redistribution: FORBIDDEN
    vi: "Branch không biết surplus của branch khác — không có energy donation"
  
  exhaustion_scope:
    branch_exhaustion: "Abort chỉ branch → cascade per partial_failure_model"
    composite_exhaustion: "Abort toàn composite immediately"
  
  post_execution:
    energy_finalize: "Tính tổng actual usage"
    surplus_release: "Unused energy released về composite pool"
    evidence: "energy_used per branch + composite total trong ALR"
```

### III.7 Cross-Branch Seal Aggregator

```yaml
feature_seal_aggregator:
  name: seal_aggregator
  
  composite_rc_id:
    formula: "BLAKE3(canonical_cbor(sorted(child_rc_ids)))"
    sorted_by: "Lexicographic order"
    deterministic: true
    vi: "Composite identity là deterministic hash của tất cả children"
  
  composite_seal:
    inputs:
      - composite_rc_id
      - unified_output_hash
      - composite_energy_used
      - execution_tree_hash
    signature: "Ed25519.Sign(BLAKE3(inputs), rcme_authority_key)"
  
  branch_seal_chain:
    each_branch_seal: "Gắn với composite_rc_id như parent"
    chain_valid: "composite_seal VALID ⟺ ALL branch_seals VALID"
    revoke_cascade: "Revoke composite → auto-revoke all branch seals"
```

---

## IV. RCME v2 State Machine — Formally Defined

```yaml
rcme_v2_state_machine:
  
  states:
    Idle:
      description: "Chờ RC execution request"
    
    Loading:
      description: "Load RC artifacts, verify seals"
      on_fail: → Failed(SEAL_INVALID)
    
    GraphBuilding:
      description: "Build DAG, detect cycles, topological sort"
      on_cycle: → Failed(CIRCULAR_DEPENDENCY)
    
    ConflictScan:
      description: "Pre-execution conflict resolution"
      on_unresolvable: → Failed(AMBIGUOUS_CONFLICT)
    
    EnergyAllocating:
      description: "Allocate AEP per branch"
      on_budget_exceeded: → Failed(ENERGY_LIMIT)
    
    Executing:
      description: "Multi-branch composite execution"
      sub_states:
        ExecutingParallelGroup_N: "Executing parallel group N"
        MergingGroup_N: "Merging outputs của group N"
      on_branch_fail: → Compensating
    
    Compensating:
      description: "Backward compensation sau partial failure"
      on_complete: → Failed(PARTIAL_FAILURE)
    
    Sealing:
      description: "Seal composite evidence"
    
    Emitting:
      description: "Emit ALR to Poly Ledger"
    
    Completed:
      terminal: true
    
    Failed:
      terminal: true
      requires: FailureReason
  
  transitions:
    Idle → Loading: "on execution_request received"
    Loading → GraphBuilding: "all seals valid"
    GraphBuilding → ConflictScan: "DAG valid, sorted"
    ConflictScan → EnergyAllocating: "conflicts resolved"
    EnergyAllocating → Executing: "energy allocated"
    Executing → Sealing: "all branches completed"
    Executing → Compensating: "any branch failed"
    Compensating → Failed: "compensation complete"
    Sealing → Emitting: "composite seal valid"
    Emitting → Completed: "ALR written"
  
  invariants:
    - "RCME không mutate RC Frame artifacts"
    - "RCME không expand authority beyond composite_mask"
    - "Evidence emission không thể be suppressed"
    - "All state transitions emit evidence"
```

---

## V. Composite Evidence Structure

```yaml
composite_evidence_structure:
  
  alr_entry:
    # Top-level composite evidence
    composite_rc_id: Hash256
    composite_status: "COMPLETED | ABORTED"
    composite_abort_reason: "AbortReason | null"
    composite_authority_mask_hash: Hash256
    
    execution_metadata:
      total_energy_used: uint64
      total_energy_limit: uint64
      branch_count: uint8
      parallel_groups: uint8
      execution_duration_epochs: uint64
    
    execution_tree:
      tree_hash: Hash256  # Hash của toàn bộ execution tree
      
      branches: "List<BranchEvidence>"
    
    conflict_log:
      conflicts: "List<ConflictRecord>"
      vi: "Ghi lại mọi conflict, dù đã resolved"
    
    composite_seal: SealRecord
    poly_ledger_sequence: uint64
  
  branch_evidence:
    branch_rc_id: Hash256
    branch_dimension: Dimension
    branch_status: "COMPLETED | ABORTED | COMPENSATED"
    branch_abort_reason: "AbortReason | null"
    
    execution_detail:
      branch_energy_used: uint64
      branch_energy_limit: uint64
      branch_output_hash: Hash256
      branch_execution_order: uint8
      branch_parallel_group: uint8
    
    branch_seal: SealRecord
  
  conflict_record:
    conflict_id: Hash256
    branches_involved: [Hash256, Hash256]
    conflict_type: "ALLOW_vs_DENY | AMBIGUOUS_PRECEDENCE | SCOPE_ESCALATION"
    resolution: "DENY | ALLOW | ESCALATED_TO_RC_L3"
    resolved_by: "dimension_precedence | rc_l3_arbitration"
```

---

## VI. RCME v1 → v2 Migration Path

```yaml
migration_path:
  principle: "Không breaking change cho RCME v1 workflows"
  
  backward_compatibility:
    single_branch_rc:
      behavior: "RCME v2 execute single-branch RC giống RCME v1"
      performance: "No overhead từ multi-branch features"
    
    v1_api_compatibility:
      rule: "Mọi RCME v1 API call vẫn valid trong v2"
      implementation: "v1 API là subset của v2 API"
  
  feature_activation:
    multi_branch_mode:
      activation: "RC có multiple domain references → auto multi-branch"
      explicit: "execution_mode: MULTI_BRANCH trong composite rc_yaml"
      default: SINGLE_BRANCH    # Safe default
  
  deployment_strategy:
    step_1: "Deploy RCME v2 trong SINGLE_BRANCH mode"
    step_2: "Run parallel với RCME v1 — verify output identical"
    step_3: "Enable MULTI_BRANCH mode cho new composite workflows"
    step_4: "Gradually migrate existing single-branch to v2"
    step_5: "Deprecate RCME v1 sau 6 tháng grace period"
  
  compatibility_matrix:
    rcme_v1_rc_on_v2: "WORKS — full backward compatible"
    rcme_v2_rc_on_v1: "FAILS — v1 không hiểu multi-branch"
    
  version_negotiation:
    field: "meta.toml.rcme_compat"
    example:
      single_branch_rc: "rcme_compat: '>=1.0.0'"   # Works on v1 and v2
      multi_branch_rc: "rcme_compat: '>=2.0.0'"    # Requires v2
```

---

## VII. Observability & Metrics

```yaml
observability:
  
  opentelemetry_traces:
    composite_execution_span:
      attributes:
        - composite_rc_id
        - branch_count
        - parallel_groups
        - total_energy_used
        - conflict_count
    
    branch_execution_span:
      parent: composite_execution_span
      attributes:
        - branch_rc_id
        - dimension
        - execution_order
        - energy_used
        - status
  
  key_metrics:
    rcme_execution_duration_ms: histogram
    rcme_energy_used_aep: histogram
    rcme_branch_count: histogram
    rcme_conflict_count: counter
    rcme_partial_failure_count: counter
    rcme_compensation_count: counter
    rcme_seal_verification_duration_ms: histogram
  
  health_checks:
    - name: "RC Authority Root reachable"
    - name: "Poly Ledger writer connected"
    - name: "TEE attestation valid"
    - name: "Oracle RC-K responsive"
```

---

## VIII. Security Model

```yaml
security_model:
  
  trusted_components:
    rcme_kernel:
      trust_level: HIGH
      verification: "Formal verification (Kani model checker)"
      tee_required: true
    
    rcvm_per_branch:
      trust_level: HIGH
      isolation: "Separate Wasmtime instance per branch"
      no_cross_branch_memory: true
    
    seal_verifier:
      trust_level: HIGH
      algorithm: "Ed25519 + BLAKE3"
  
  untrusted_components:
    branch_bytecode:
      trust: ZERO
      sandboxed_by: Wasmtime
    
    oracle_inputs:
      trust: ZERO
      must_be_sealed_before_injection: true
    
    external_api:
      trust: ZERO
      not_in_tee: true
  
  attack_surface_reduction:
    kernel_loc_target: "< 5,000 lines Rust (no_std)"
    no_dynamic_allocation_in_critical_path: true
    all_inter_branch_communication_sealed: true
```

---

```yaml
footer:
  status: CANONICAL
  version: "2.0.0"
  audit_source: "RC://audit.csa.rc-root-rcme-v2.v1"
  
  implementation_checklist:
    p0: ["rc_id formula v1.1", "topological sort", "partial failure model", "branch isolation"]
    p1: ["conflict resolution", "composite energy model", "seal aggregator"]
    p2: ["v1 migration path", "observability", "formal verification"]
  
  localization_notes:
    vi: "Primary — 85% Vietnamese narrative"
    zh: "State machine và execution_plan sections priority"
    ar: "RTL: execution flow diagrams cần mirror"
    fr: "Security model + authority terms cần EU legal alignment"
  
  next: "RC://implementation.rcme.v2.roadmap"
```
