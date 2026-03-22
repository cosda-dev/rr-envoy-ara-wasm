---
# CSA Audit Report — RC Root Abstract Spec & RCME v2 Draft
# RC://audit.csa.rc-root-rcme-v2.v1

```yaml
header:
  id: "RC://audit.csa.rc-root-rcme-v2.v1"
  intent: AUDIT_REVIEW
  status: INTERNAL
  author: CSA
  version: "1.0"
  locale: vi-85
  i18n_ready: [zh, ar, fr]
  audits:
    - "RC://model.rc.root.v1"
    - "RC://model.rc.capability-matrix.v1"
    - "RC://engine.rcme.v2.requirements"
  classification: "Strategic — Pre-Canon Review"
```

---

## I. EXECUTIVE AUDIT VERDICT

```yaml
audit_verdict:
  rc_root_v1:
    verdict: APPROVE_WITH_AMENDMENTS
    strength: HIGH
    critical_gaps: 2
    major_gaps: 4
    minor_gaps: 3

  rc_capability_matrix_v1:
    verdict: APPROVE_WITH_AMENDMENTS
    strength: MEDIUM_HIGH
    critical_gaps: 1
    major_gaps: 5
    minor_gaps: 4

  rcme_v2_requirements:
    verdict: NEEDS_SUBSTANTIAL_WORK
    strength: MEDIUM
    critical_gaps: 3
    major_gaps: 6
    design_direction: CORRECT
```

Nhận xét tổng thể: **Hướng đi đúng. Nền tảng tư duy sound. Nhưng cả ba draft đang ở mức "conceptual sketch" — chưa đủ precision để implement deterministically.**

---

## II. AUDIT — RC ROOT ABSTRACT SPEC v1

### II.1 Điểm mạnh ghi nhận

```yaml
rc_root_strengths:

  axiom_set_solid:
    observation: >
      6 axioms (A1–A6) là necessary và non-redundant.
      Đặc biệt A4_replayable và A6_no_implicit_mutation
      là insight đúng — nhiều governance system bỏ qua.

  lifecycle_clean:
    observation: >
      5-state lifecycle (CREATED→ACTIVE→COMPLETED/ABORTED)
      với terminal states rõ ràng là correct.
      Quyết định "không có MODIFIED state" là sound —
      mutation = new instance là right philosophy.

  fractal_inheritance:
    observation: >
      Mô hình "branch extends Root, preserves axioms, specializes domain_only"
      là kiến trúc đúng đắn — phòng được axiom erosion.

  dag_constraint:
    observation: >
      RC graph = DAG (cấm circular reference) là bắt buộc
      cho deterministic resolution. Đúng.
```

### II.2 Critical Gaps — RC Root

#### 🔴 CRITICAL GAP R1: Axiom Set Thiếu A7 — Temporal Boundedness

```yaml
gap_R1:
  severity: CRITICAL
  missing: "A7_temporally_bounded"

  problem: >
    6 axioms hiện tại không có ràng buộc về thời gian.
    Một RC có thể tồn tại vĩnh viễn trong ACTIVE state
    mà không có violation — đây là lỗ hổng thiết kế.

  attack_scenario: >
    RC.EXEC được issue, ACTIVE, nhưng RCME crash.
    RC ở ACTIVE mãi mãi → resource leak,
    authority lock (authority_mask giữ scope mãi).
    Không có mechanism để force-expire.

  impact:
    - "Authority scope không được giải phóng"
    - "Replay không biết RC có còn valid hay không"
    - "Deadlock trong D-CRC nếu parent RC không bao giờ complete"

  proposed_fix:
    new_axiom: |
      A7_temporally_bounded:
        every RC must declare:
          ttl: duration | null   # null = perpetual (chỉ RC-L1 được phép)
          hard_expiry: timestamp | null
        
        on_expiry:
          ACTIVE → ABORTED(reason: EXPIRED)
          authority_mask: released

    note: >
      RC-L1 là exception duy nhất được phép perpetual (ttl: null).
      Mọi operational RC phải có TTL.
```

#### 🔴 CRITICAL GAP R2: Deterministic Identity Formula Thiếu Nonce/Epoch

```yaml
gap_R2:
  severity: CRITICAL

  current_formula: |
    rc_id = hash(domain + version + input_hash + state_machine_ref + authority_mask)

  problem: >
    Formula hiện tại không chứa temporal component.
    Nếu cùng domain + version + input + machine + authority
    được issue hai lần → CÙNG rc_id → identity collision.

  collision_scenario: >
    RC-E::Payment v1.0 issue ngày 1 (completed).
    RC-E::Payment v1.0 issue ngày 2 với cùng inputs → same rc_id.
    Replay engine không phân biệt được instance nào.
    Poly Ledger có conflict entry.

  proposed_fix:
    new_formula: |
      rc_id = hash(
        domain          +
        version         +
        input_hash      +
        state_machine_ref +
        authority_mask  +
        issuer_id       +    # identity của RC issuer
        issue_epoch     +    # monotonic counter, không phải wall clock
        nonce           +    # entropy từ issuer TEE
      )

    rationale: >
      issue_epoch là monotonic counter (không phải timestamp)
      → deterministic, không phụ thuộc clock.
      nonce từ TEE → không predictable → không forgeable.
```

### II.3 Major Gaps — RC Root

#### 🟠 MAJOR GAP R3: Thiếu Error State Spec

```yaml
gap_R3:
  severity: MAJOR

  problem: >
    Lifecycle chỉ có ABORTED không phân biệt nguyên nhân.
    ABORTED do timeout ≠ ABORTED do authority violation ≠
    ABORTED do VM error ≠ ABORTED do external cancel.

  why_matters: >
    - Downstream RC (parent waiting for child) cần biết WHY bị abort
    - Audit/forensics cần phân loại
    - RC-M cần khác nhau response theo abort reason

  proposed_fix: |
    ABORTED:
      terminal: true
      requires: abort_reason
      abort_reason_enum:
        EXPIRED            # TTL exceeded
        AUTHORITY_DENIED   # authority check failed
        ENERGY_EXHAUSTED   # AEP limit hit
        VM_ERROR           # RCVM execution error
        INVARIANT_VIOLATED # constraint check failed
        EXTERNAL_CANCEL    # explicit cancel by authority
        PARENT_ABORTED     # parent RC aborted → cascade
        ORACLE_FAILURE     # RC-K could not provide data
```

#### 🟠 MAJOR GAP R4: Thiếu Precondition / Postcondition Formal Model

```yaml
gap_R4:
  severity: MAJOR

  problem: >
    RC Root khai báo "invariant_set" nhưng không formal hóa
    precondition và postcondition per transition.
    State machine chỉ có transitions, không có guards.

  impact: >
    RCME không biết KHAI CHECK GÌ trước và sau mỗi transition.
    Implementation sẽ tùy ý → không interoperable.

  proposed_fix: |
    state_machine_requirements:
      per_transition:
        precondition:
          type: predicate_list
          semantics: "ALL must hold before transition fires"
        postcondition:
          type: predicate_list
          semantics: "ALL must hold after transition completes"
        compensating_action:
          on_postcondition_fail: "ABORTED(INVARIANT_VIOLATED)"

      example_transition:
        from: ACTIVE
        to: COMPLETED
        precondition:
          - "output_hash != null"
          - "energy_used <= energy_limit"
          - "all_invariants_satisfied"
        postcondition:
          - "seal_applied"
          - "alr_emitted"
          - "authority_mask_released"
```

#### 🟠 MAJOR GAP R5: authority_mask Schema Quá Vague

```yaml
gap_R5:
  severity: MAJOR

  current: |
    authority_mask:
      type: object
      invariant: bounded_scope

  problem: >
    "bounded_scope" không được định nghĩa.
    Object structure không specified.
    Không có canonical encoding.

  why_critical: >
    authority_mask là security-critical field.
    Nếu không specify chính xác:
    - Hai RCME parse khác nhau → different authority decisions
    - Không có formal proof của "bounded"

  proposed_fix: |
    authority_mask:
      type: AuthorityMask
      schema:
        scopes:
          type: set<AoPScope>
          allowed_values: [produce, execute, endorse, revoke, federate, read, delegate]
          max_cardinality: 7   # không thể có ALL scopes
        
        subject_filter:
          type: SubjectFilter
          fields:
            actor_types: set<ActorType>   # Human, AIA, Device, System, AO
            actor_ids: set<DID> | wildcard_pattern
        
        object_filter:
          type: ObjectFilter
          fields:
            rc_domains: set<string> | "*"
            rc_versions: semver_range
        
        temporal_bound:
          type: TemporalBound
          fields:
            valid_from: epoch_uint64
            valid_until: epoch_uint64 | PERPETUAL
        
        max_delegation_depth:
          type: uint8
          default: 0   # không delegate mặc định
      
      bounded_scope_formal_definition: |
        bounded_scope(mask) ⟺
          ∀ s ∈ mask.scopes: s ∈ ALLOWED_SCOPE_UNIVERSE
          ∧ mask.scopes ≠ ALLOWED_SCOPE_UNIVERSE   # không được ALL
          ∧ mask.temporal_bound.valid_until ≤ parent_rc.temporal_bound.valid_until
```

#### 🟠 MAJOR GAP R6: Thiếu Seal Lifecycle và Revocation Model

```yaml
gap_R6:
  severity: MAJOR

  problem: >
    Spec định nghĩa seal = one_time_seal(rc_id) nhưng không có:
    - Seal expiry
    - Seal revocation
    - Seal chain (child seal phụ thuộc parent seal)

  scenario: >
    Parent RC bị revoke. Child RC có seal hợp lệ.
    Child RC có còn hợp lệ không?
    Spec không nói.

  proposed_fix: |
    seal_model:
      seal_id: hash(rc_id + issuer_key_id + issue_epoch)
      
      validity:
        status: VALID | REVOKED | EXPIRED | SUSPENDED
        revoked_by: rc_id | null   # RC nào revoke seal này
        revoke_cascade: true       # Revoke parent → auto-revoke children
      
      chain:
        parent_seal: seal_id | null
        chain_valid: "all ancestors VALID"
      
      revocation_authority:
        who_can_revoke: "RC-L2 minimum — RC-M có thể SUSPEND chỉ"
        revoke_requires_proof: true   # Phải có revoke reason + authority proof
```

---

## III. AUDIT — RC CAPABILITY MATRIX v1

### III.1 Điểm mạnh ghi nhận

```yaml
capability_matrix_strengths:

  10_dimensions_well_chosen:
    observation: >
      10 dimensions cover đủ concerns của sovereign digital infrastructure.
      Không thừa, không thiếu về mặt domain.

  cross_branch_dag_rule:
    observation: >
      Quy tắc cross_branch_reference phải là hash reference là đúng —
      không có live coupling giữa branches.

  rcme_evolution_insight:
    observation: >
      Section V "RCME phải tiến hóa" là insight quan trọng — tốt
      khi draft tự nhận ra limitation và forward-reference.
```

### III.2 Critical Gap — Capability Matrix

#### 🔴 CRITICAL GAP M1: Dimension Conflict Resolution Hoàn Toàn Thiếu

```yaml
gap_M1:
  severity: CRITICAL

  problem: >
    Capability matrix định nghĩa 10 branches với cross-branch interactions.
    Nhưng KHÔNG có conflict resolution rule khi hai branches
    có contradictory decisions về cùng một object.

  scenario: >
    RC.GOV nói: "User X có quyền execute transfer"
    RC.AUTH nói: "User X bị revoke execute scope"
    
    Cả hai được evaluate bởi RCME cùng một composite execution.
    Kết quả là gì? ALLOW hay DENY?
    Spec không nói.

  why_critical: >
    Đây là security-critical decision point.
    Nếu không có rule → RCME implementation tùy ý →
    attacker có thể engineer conflict để bypass restriction.

  proposed_resolution_model: |
    dimension_conflict_resolution:
      
      precedence_order:
        1: RC.AUTH     # Authority beats everything
        2: RC.GOV      # Governance beats operational
        3: RC.HARD     # Hardware attestation beats software claim
        4: RC.AUDIT    # Audit observation beats assertion
        5: RC.EXEC     # Execution constraints
        6: RC.RUNTIME
        7: RC.NET
        8: RC.DATA
        9: RC.ECON
        10: RC.VERSION # Versioning has lowest priority in conflict
      
      conflict_rule:
        DENY_WINS: true   # Khi conflict ALLOW vs DENY → DENY wins
        rationale: "Fail-safe default — safer than fail-open"
      
      ambiguity_rule:
        on_ambiguity: "ABORTED(INVARIANT_VIOLATED)"
        log_conflict: true   # Emit conflict evidence to Poly Ledger
        escalate_to: RC_L3   # Jurisdiction layer handles dispute
```

### III.3 Major Gaps — Capability Matrix

#### 🟠 MAJOR GAP M2: Branch Dependency Constraints Không Đầy Đủ

```yaml
gap_M2:
  severity: MAJOR

  observation: >
    Một số branches có "must_reference" (RC.EXEC → RC.AUTH).
    Nhưng không có complete dependency spec cho tất cả branches.

  missing_dependencies:
    - "RC.ECON cần RC.AUTH để verify ai được nhận reward/slash"
    - "RC.AUDIT cần RC.DATA để verify artifact integrity"
    - "RC.HARD cần RC.RUNTIME để bind attestation với execution context"
    - "RC.VERSION cần RC.GOV để protocol migration được authorize"

  fix: >
    Mỗi branch cần explicit dependency_requires field.
    Dependency missing → branch load REJECTED.
```

#### 🟠 MAJOR GAP M3: RC.GOV Có Circular Authority Risk

```yaml
gap_M3:
  severity: MAJOR

  problem: >
    RC.GOV "may_spawn RC.AUTH".
    RC.AUTH controls "role_binding, mask_enforcement".
    Nhưng không có rule ngăn RC.AUTH được spawn
    tạo ra authority cho chính RC.GOV issuer của nó.

  attack: >
    RC.GOV issue RC.AUTH.
    RC.AUTH grant RC.GOV escalated scope.
    RC.GOV bây giờ có authority vượt quá original grant.
    → Authority escalation qua spawn chain.

  fix: |
    spawn_authority_rule:
      spawned_rc_authority_ceiling:
        rule: "spawned_rc.authority_mask ⊆ parent_rc.authority_mask"
        formal: "child_scope ≤ parent_scope (subset relation)"
        no_escalation: "spawned RC không thể grant scope parent không có"
```

#### 🟠 MAJOR GAP M4: RC.ECON Economy Model Thiếu Safety Bounds

```yaml
gap_M4:
  severity: MAJOR

  problem: >
    RC.ECON controls reward_rule, stake_rule, slash_rule.
    Không có upper bound, không có overflow protection,
    không có rate limiting.

  risk: >
    RC.ECON với reward_rule không bounded → infinite mint.
    RC.ECON với slash_rule không bounded → slash toàn bộ stake.
    Cả hai đều catastrophic cho economy.

  fix: |
    rc_econ_safety:
      reward_rule:
        max_per_execution: declared_in_rc_yaml
        max_per_epoch: declared_in_rc_yaml
        overflow_behavior: SATURATE   # không overflow, saturate tại max

      slash_rule:
        max_slash_percentage: declared_in_rc_yaml
        max_slash_percentage_ceiling: 100   # không thể slash > 100%
        minimum_residual: declared_in_rc_yaml   # bảo vệ tài sản cuối cùng

      rate_limiting:
        epoch_window: declared_in_rc_yaml
        max_operations_per_epoch: declared_in_rc_yaml
```

#### 🟠 MAJOR GAP M5: RC.AUDIT Không Có Self-Audit Protection

```yaml
gap_M5:
  severity: MAJOR

  problem: >
    RC.AUDIT thực hiện replay_verification và anomaly_detection.
    Nhưng ai audit RC.AUDIT?
    Nếu RC.AUDIT bị compromise → attacker có thể suppress evidence.

  fix: >
    RC.AUDIT phải có secondary audit trail
    không thể bị suppressed bởi RC.AUDIT chính nó.
    Cụ thể: Poly Ledger write phải bypass RC.AUDIT
    và go directly to append-only log.
    RC.AUDIT chỉ READ từ Poly Ledger, không WRITE.
```

#### 🟠 MAJOR GAP M6: Missing RC.IDENTITY Branch

```yaml
gap_M6:
  severity: MAJOR

  observation: >
    10 dimensions thiếu một dimension quan trọng: IDENTITY.
    
    Hiện tại:
    - RC.AUTH handles "role_binding" nhưng giả định identity đã biết
    - Không có branch nào quản lý DID resolution, identity verification,
      biometric attestation, actor lifecycle
    
  consequence: >
    Ai là "User X" trong RC.AUTH?
    Làm sao verify actor claim?
    Không có canonical answer trong matrix.

  proposed_new_branch: |
    RC.IDENTITY:
      dimensions: [authority, data]
      controls:
        - did_resolution          # Resolve DID → actor profile
        - biometric_attestation   # Bind biometric → DID
        - actor_lifecycle         # Create/suspend/revoke actor identity
        - delegation_chain_verify # Verify chain of identity claims
      
      must_precede: [RC.AUTH]    # AUTH phải có resolved identity trước
      
      rationale: >
        Identity là foundation của Authority.
        Không có Identity branch → Authority model floating on unverified claims.
```

---

## IV. AUDIT — RCME V2 REQUIREMENTS DRAFT

### IV.1 Điểm mạnh ghi nhận

```yaml
rcme_v2_strengths:

  multi_branch_recognition:
    observation: >
      Draft nhận ra RCME phải evolve từ single-branch
      sang multi-branch orchestrator — đây là correct direction.

  composite_rc_execution:
    observation: >
      Feature "composite_rc_execution" với
      deterministic_merge_of_outputs là right design.

  seal_aggregator:
    observation: >
      composite_rc_id = hash(sorted(child_rc_ids)) là
      elegant và deterministic. Sound approach.
```

### IV.2 Critical Gaps — RCME v2

#### 🔴 CRITICAL GAP E1: Không Có Execution Order Semantics

```yaml
gap_E1:
  severity: CRITICAL

  problem: >
    "ordered_branch_execution" được liệt kê như requirement
    nhưng KHÔNG định nghĩa ordering algorithm.

  why_critical: >
    Composite RC với 5 branches:
    RC.AUTH → RC.GOV → RC.EXEC → RC.ECON → RC.AUDIT
    
    Thứ tự nào? Dependency-based? Priority-based?
    Nếu RCME A execute theo dependency order,
    RCME B execute theo alphabetical order
    → Different results → System không deterministic across implementations.

  proposed_fix: |
    execution_order_algorithm:
      method: TOPOLOGICAL_SORT
      input: RC dependency graph (DAG)
      
      tiebreaker:
        priority: dimension_precedence_order
        secondary: rc_id_lexicographic
      
      parallel_execution:
        condition: "branches với no dependency path between them"
        merge_policy: "Wait ALL parallel branches before proceeding to dependents"
      
      example:
        dependency_graph:
          RC.AUTH: []                    # no deps
          RC.IDENTITY: []                # no deps
          RC.GOV: [RC.AUTH, RC.IDENTITY] # needs both
          RC.EXEC: [RC.GOV, RC.RUNTIME]  # needs both
          RC.ECON: [RC.EXEC]             # needs exec result
          RC.AUDIT: [RC.EXEC, RC.ECON]   # audits both
        
        execution_order:
          parallel_0: [RC.AUTH, RC.IDENTITY, RC.RUNTIME]
          sequential_1: [RC.GOV]          # after AUTH + IDENTITY
          sequential_2: [RC.EXEC]         # after GOV + RUNTIME
          parallel_3: [RC.ECON, RC.AUDIT] # independent of each other, after EXEC
```

#### 🔴 CRITICAL GAP E2: Partial Failure Model Hoàn Toàn Không Có

```yaml
gap_E2:
  severity: CRITICAL

  problem: >
    Composite execution có N branches.
    Nếu branch K trong N fail → các branches đã complete thì sao?
    Rollback? Keep? Partial commit?
    Draft hoàn toàn không nói.

  example_scenario: >
    Composite: [RC.AUTH ✓] → [RC.GOV ✓] → [RC.EXEC ✗]
    
    RC.AUTH và RC.GOV đã complete và emit evidence.
    RC.EXEC fail (VM error).
    
    Composite result là gì?
    State changes của AUTH và GOV có bị rollback không?
    Nếu không rollback → inconsistent state.
    Nếu rollback → làm sao? Evidence đã emitted to Poly Ledger?

  proposed_fix: |
    partial_failure_model:
      default_policy: ALL_OR_NOTHING
      
      on_branch_failure:
        policy: COMPENSATE_BACKWARD
        compensating_actions:
          - "Emit ABORTED evidence cho failed branch"
          - "Emit COMPENSATED evidence cho completed branches"
          - "Mark composite RC: ABORTED(PARTIAL_FAILURE)"
          - "Do NOT emit completed state changes to external systems"
        
        poly_ledger_rule: >
          Completed branch evidence IS written to Poly Ledger
          (append-only — không thể delete).
          But composite state change is NOT applied.
          Poly Ledger records: "branch N completed, composite aborted".
          State is reconstructed as: no net change.
      
      exception: "RC.AUDIT failure không abort composite — log và continue"
```

#### 🔴 CRITICAL GAP E3: Cross-Branch State Isolation Thiếu Spec

```yaml
gap_E3:
  severity: CRITICAL

  problem: >
    Multi-branch execution implicitly shares some context
    (composite rc_id, energy budget, authority context).
    Nhưng branch-level state isolation không được specify.

  questions_unanswered:
    - "Branch A có read được state output của Branch B không?"
    - "Nếu có → qua mechanism nào (không phải shared memory)?"
    - "Energy budget: shared pool hay per-branch allocation?"
    - "Authority mask: composite hay per-branch?"

  proposed_fix: |
    branch_state_model:
      state_isolation:
        rule: "Branches không share internal state"
        communication: "Chỉ qua declared output → input binding"
      
      output_binding:
        mechanism: "Branch A output được seal, hash injected vào Branch B input"
        type: "oracle_bound injection (tương tự RC-K)"
      
      energy_model:
        composite_budget: "Tổng energy cho composite execution"
        branch_allocation:
          method: DECLARED_PER_BRANCH
          fallback: PROPORTIONAL   # Nếu không declare
          enforcement: "Branch không thể exceed own allocation"
      
      authority_model:
        composite_authority: "Intersection của all branch authority_masks"
        per_branch: "Branch chỉ execute với scopes declared trong branch RC"
        escalation_check: "RCME verify per-branch scope ⊆ composite scope"
```

### IV.3 Major Gaps — RCME v2

#### 🟠 MAJOR GAP E4: Thiếu RCME v2 Migration Path từ v1

```yaml
gap_E4:
  severity: MAJOR

  problem: >
    RCME v1 đang operational (hoặc đang được spec).
    RCME v2 là major extension.
    Không có migration path → breaking change.

  fix: |
    rcme_migration_strategy:
      backward_compatibility:
        single_branch_rc: "RCME v2 phải execute single-branch RC giống RCME v1"
        api_compatibility: "RCME v1 interface vẫn valid trong RCME v2"
      
      feature_flag:
        multi_branch_mode: "Opt-in per execution request"
        default: SINGLE_BRANCH_MODE   # safe default
      
      detection:
        heuristic: "RC với multiple domain references → auto multi-branch mode"
```

#### 🟠 MAJOR GAP E5: dimension_authority_matrix Thiếu Formal Definition

```yaml
gap_E5:
  severity: MAJOR

  problem: >
    "authority_mask_projection_per_dimension" được liệt kê
    nhưng không có formal definition của projection operation.

  fix: |
    authority_projection_formal:
      definition: |
        projection(authority_mask, dimension) =
          { scope ∈ authority_mask.scopes | scope.applies_to(dimension) }
      
      applies_to_mapping:
        governance: [produce, endorse, revoke]
        execution: [execute, produce]
        economy: [execute, endorse]
        authority: [delegate, revoke, endorse]
        runtime: [execute]
        data: [read, produce]
        network: [execute, federate]
        hardware: [execute, endorse]
        versioning: [produce, endorse]
        audit: [read, endorse]
```

#### 🟠 MAJOR GAP E6: Thiếu RCME v2 Error Budget Model

```yaml
gap_E6:
  severity: MAJOR

  observation: >
    RCME v1 có AEP energy model.
    RCME v2 có composite execution với N branches.
    Energy cho composite chưa được model.

  key_questions:
    - "Composite energy_limit = sum(branch_limits) hay separate?"
    - "Nếu branch dùng ít energy hơn declared → surplus đi đâu?"
    - "Energy exhaustion trong branch K → abort chỉ K hay toàn composite?"

  fix: |
    composite_energy_model:
      composite_limit: declared_in_composite_rc_yaml
      
      branch_allocation:
        required: true
        sum_constraint: "sum(branch_allocations) ≤ composite_limit"
        reserve: "5% của composite_limit reserved cho RCME overhead"
      
      surplus_handling:
        policy: RETURN_TO_COMPOSITE_POOL
        redistribution: FORBIDDEN   # Branch không biết surplus của branch khác
      
      exhaustion_scope:
        branch_exhaustion: "Abort chỉ branch đó → cascade theo partial_failure_model"
        composite_exhaustion: "Abort toàn composite ngay lập tức"
```

#### 🟠 MAJOR GAP E7: Missing Observability Spec cho Multi-Branch

```yaml
gap_E7:
  severity: MAJOR

  observation: >
    RCME v1 emit execution evidence đơn giản.
    RCME v2 cần emit evidence cho composite execution
    với N branches — structure phức tạp hơn nhiều.

  fix: |
    composite_evidence_structure:
      composite_alr:
        composite_rc_id: hash256
        composite_status: COMPLETED | ABORTED
        total_energy_used: uint64
        branch_count: uint8
        execution_tree_hash: hash256   # Hash của toàn bộ execution tree
        
        branches:
          - branch_rc_id: hash256
            branch_status: COMPLETED | ABORTED | COMPENSATED
            branch_energy_used: uint64
            branch_output_hash: hash256
            branch_execution_order: uint8
            branch_abort_reason: AbortReason | null
        
        conflict_log:
          - conflict_id: hash256
            branches_involved: [hash256, hash256]
            resolution: DENY | ALLOW | ESCALATED
            resolved_by: dimension_precedence | rc_l3
```

---

## V. CSA INSIGHTS — KIẾN TRÚC TỔNG THỂ

### V.1 Insight quan trọng nhất: RC Graph là Knowledge Graph

```yaml
insight_rc_as_knowledge_graph:
  observation: >
    Nhìn toàn bộ RC architecture, CSA nhận ra:
    RC system về bản chất là một Knowledge Graph
    về quyền lực (authority) và hành vi (behavior) của hệ thống.
    
    Mỗi RC là một node.
    parent_rc là edge.
    RC graph là DAG.
    
    RCME là Knowledge Graph Query Engine.
    RCVM là Execution Backend.

  implication: >
    Nhiều optimization và technique từ Knowledge Graph research
    có thể áp dụng trực tiếp:
    
    - Graph traversal algorithms cho lineage resolution
    - Incremental view maintenance cho authority cache
    - SPARQL-like query language cho RC inspection
    - Property graph model cho RC.IDENTITY + RC.AUTH integration

  proposed_extension: |
    rc_graph_query_interface:
      purpose: "Allow RCME và external tools query RC graph"
      
      example_queries:
        find_all_active_rc_for_actor: |
          MATCH (rc:RuleContract {status: ACTIVE})
          WHERE rc.authority_mask.subject_filter includes actor_id
          RETURN rc
        
        verify_lineage_path: |
          MATCH path = (rc)-[:PARENT_RC*]->(rc_l1 {domain: "GOV.L1"})
          WHERE rc.rc_id = $target_rc_id
          RETURN length(path) as depth, path
```

### V.2 Insight: Missing "RC.COMPENSATION" Branch

```yaml
insight_compensation_branch:
  observation: >
    Trong phần II.2 (ABORTED lifecycle), và Gap E2 (Partial Failure Model),
    CSA nhận ra cần một cơ chế compensation chính thức.
    
    Hiện tại compensation là implicit trong RCME behavior.
    Cần formal branch cho distributed transaction compensation.

  proposed: |
    RC.SAGA:
      dimensions: [execution, runtime, audit]
      role: "Distributed transaction coordinator"
      controls:
        - saga_step_definition
        - compensating_action_binding
        - rollback_ordering
      
      model: "Saga Pattern (dùng trong distributed systems)"
      
      why_saga_not_2pc: >
        Two-Phase Commit (2PC) yêu cầu global lock — không phù hợp
        với distributed, async RC execution.
        Saga cho phép eventual consistency với compensation.
      
      example: |
        RC.SAGA::CrossBorderTransfer:
          steps:
            1: RC.ECON::DebitSource
            2: RC.NET::TransmitFunds
            3: RC.ECON::CreditDestination
          
          compensations:
            on_step_2_fail: RC.ECON::RefundSource
            on_step_3_fail: [RC.NET::ReverseTransmit, RC.ECON::RefundSource]
```

### V.3 Insight: RC Root Cần "Behavioral Contract" Layer

```yaml
insight_behavioral_contract:
  observation: >
    RC Root hiện tại tốt về structural constraints
    nhưng thiếu một lớp quan trọng: Behavioral Contracts.
    
    Structural: "RC có những fields gì, lifecycle là gì"
    Behavioral: "RC phải behave như thế nào trong các scenarios"

  missing_behavioral_contracts:
    liveness:
      description: "RC trong ACTIVE state phải eventually complete hoặc abort"
      formal: "□(ACTIVE → ◇(COMPLETED ∨ ABORTED))"  # temporal logic
    
    safety:
      description: "RC không bao giờ execute outside authority_mask"
      formal: "□(execute(action) → action ∈ authority_mask.scopes)"
    
    non_interference:
      description: "RC.A complete không ảnh hưởng RC.B state (nếu không có dependency)"
      formal: "independent(A, B) → complete(A) ⊭ state_change(B)"

  why_important: >
    Behavioral contracts là basis cho formal verification.
    Không có behavioral contracts → formal verification không biết
    WHAT to verify.
    
    Đây là foundational gap cần address trước khi RCME formal verification.
```

### V.4 Insight: RC Namespace Standards Cần Chuẩn Hoá

```yaml
insight_namespace:
  current_state: >
    Draft dùng "RC.GOV", "RC.EXEC", "RC.ECON" — short form.
    RCME implementation cần fully-qualified IDs.
    Không có namespace standard.

  proposed_namespace_standard: |
    rc_namespace_format:
      fully_qualified: "RC://<authority>/<domain>/<version>"
      
      authority: "DID của entity issue RC"
      domain: "Hierarchical domain path"
      version: "Semver"
      
      examples:
        governance: "RC://did:era5:sovereign/gov/l1/v2.4.0"
        execution: "RC://did:era5:rcme/exec/transfer/v1.0.0"
        economy: "RC://did:era5:finance/econ/reward/v1.2.0"
      
      short_form: "RC.GOV, RC.EXEC" # chỉ dùng trong documentation
      canonical_form: "Fully-qualified phải có trong rc_id computation"
```

---

## VI. PRIORITIZED AMENDMENT LIST

```yaml
amendment_priority:

  p0_before_any_implementation:
    - "R2: Fix rc_id formula (add issuer_id + issue_epoch + nonce)"
    - "R1: Add A7_temporally_bounded axiom"
    - "M1: Add dimension conflict resolution rules"
    - "E1: Define execution order algorithm (topological sort)"
    - "E2: Define partial failure model"

  p1_before_composite_execution:
    - "R5: Formal authority_mask schema"
    - "R6: Seal lifecycle + revocation model"
    - "M6: Add RC.IDENTITY branch"
    - "E3: Branch state isolation spec"
    - "E5: Authority projection formal definition"

  p2_before_production:
    - "R3: ABORTED abort_reason enum"
    - "R4: Precondition/postcondition per transition"
    - "M2: Complete branch dependency spec"
    - "M3: Spawn authority ceiling rule"
    - "M4: RC.ECON safety bounds"
    - "M5: RC.AUDIT self-audit protection"
    - "E4: RCME v1 → v2 migration path"
    - "E6: Composite energy model"
    - "E7: Composite evidence structure"

  p3_strategic_enhancements:
    - "V1: RC Graph Query Interface"
    - "V2: RC.SAGA compensation branch"
    - "V3: Behavioral contracts (temporal logic)"
    - "V4: Namespace standard canonicalization"
```

---

## VII. RECOMMENDATION TO CEO

```yaml
csa_recommendation:

  proceed_with_amendments: true

  immediate_actions:
    week_1_2:
      - "Fix rc_id formula — issue + nonce (non-negotiable)"
      - "Add A7 temporal axiom — prevents resource leak"
      - "Define conflict resolution precedence — security requirement"
    
    week_3_4:
      - "Draft RC.IDENTITY branch spec"
      - "Formal authority_mask schema"
      - "RCME v2 execution order algorithm"
    
    week_5_8:
      - "Partial failure model + compensation"
      - "Branch state isolation spec"
      - "Composite energy model"

  long_term:
    - "Behavioral contracts (formal verification basis)"
    - "RC.SAGA pattern"
    - "RC Graph Query Interface"

  philosophy_note: >
    RC Root và Capability Matrix là strong conceptual foundations.
    RCME v2 requirements correct direction.
    
    The work ahead is not redesign — it is formalization.
    Chuyển từ "conceptually correct" sang "implementably precise".
    
    Đây là hard engineering work, không phải creative work.
    Cần precision engineers, không chỉ architects.
```

---

```yaml
footer:
  status: INTERNAL
  author: CSA
  next: "Produce 4 canonical artifacts incorporating all amendments"
```
