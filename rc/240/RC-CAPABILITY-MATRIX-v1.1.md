---
# RC://model.rc.capability-matrix.v1.1 — Branch Capability Matrix
# Full Domain Mapping + Conflict Resolution + New Branches

```yaml
header:
  id: "RC://model.rc.capability-matrix.v1.1"
  intent: DECLARE_SCHEMA
  status: CANONICAL
  version: "1.1.0"
  supersedes: "RC://model.rc.capability-matrix.v1"
  locale: vi-85
  i18n_ready:
    zh: true
    ar: true
    fr: true
  layer: Governance
  depends_on:
    - "RC://model.rc.root.v1.1"
  amendments_from_audit:
    - "M1: Dimension conflict resolution rules added"
    - "M2: Complete branch dependency spec"
    - "M3: Spawn authority ceiling applied per-branch"
    - "M4: RC.ECON safety bounds"
    - "M5: RC.AUDIT self-audit protection"
    - "M6: RC.IDENTITY branch added"
    - "RC.SAGA branch added"
    - "Namespace standard canonicalized"
```

---

## I. Capability Dimensions (12 — Amended)

<!-- i18n:vi -->
12 chiều năng lực (capability dimensions) định nghĩa không gian khả năng của toàn bộ RC fabric.
Mỗi RC branch là một **projection** của RC Root trên một hoặc nhiều dimensions.
<!-- /i18n:vi -->

<!-- i18n:placeholder:zh -->
<!-- 12个能力维度定义了整个RC织物的能力空间 -->
<!-- /i18n:placeholder:zh -->

<!-- i18n:placeholder:ar -->
<!-- 12 بُعداً من القدرات تحدد فضاء قدرات نسيج RC -->
<!-- /i18n:placeholder:ar -->

<!-- i18n:placeholder:fr -->
<!-- 12 dimensions de capacité définissent l'espace de capacité de tout le tissu RC -->
<!-- /i18n:placeholder:fr -->

```yaml
capability_dimensions:
  governance:
    index: 1
    vi: "Định nghĩa chính sách, nâng cấp giao thức, quản trị cấu trúc"
    precedence: 2    # Conflict resolution order

  execution:
    index: 2
    vi: "Build deterministic, thực thi state transition"
    precedence: 5

  economy:
    index: 3
    vi: "Quy tắc reward, stake, slash — economy fabric"
    precedence: 9

  authority:
    index: 4
    vi: "Role binding, mask enforcement, delegation chain"
    precedence: 1    # Authority beats everything in conflict

  identity:
    index: 5
    vi: "DID resolution, biometric attestation, actor lifecycle"   # NEW v1.1
    precedence: 1    # Shared precedence with authority (peer)
    note: "Identity là foundation của Authority — must precede AUTH"

  runtime:
    index: 6
    vi: "State machine invariants, isolation policy"
    precedence: 6

  data:
    index: 7
    vi: "Artifact integrity, merkle aggregation, lineage proof"
    precedence: 7

  network:
    index: 8
    vi: "Message ordering, deterministic consensus, quorum"
    precedence: 8

  hardware:
    index: 9
    vi: "Attestation binding, secure module validation"
    precedence: 3    # Hardware attestation beats software claim

  versioning:
    index: 10
    vi: "Protocol migration, backward compatibility"
    precedence: 10   # Lowest priority in conflict

  audit:
    index: 11
    vi: "Replay verification, anomaly detection"
    precedence: 4

  compensation:
    index: 12
    vi: "Saga pattern, distributed rollback, compensation actions"   # NEW v1.1
    precedence: 6    # Peer with runtime
```

---

## II. Dimension Conflict Resolution Rules

<!-- i18n:vi -->
Đây là quy tắc bảo mật quan trọng nhất của capability matrix. Khi hai branches có quyết định mâu thuẫn về cùng một đối tượng, RCME phải giải quyết theo quy tắc dưới đây.
<!-- /i18n:vi -->

```yaml
dimension_conflict_resolution:
  
  precedence_order:
    # Thứ tự ưu tiên từ cao → thấp
    1:  [RC_IDENTITY, RC_AUTH]   # Identity + Authority — highest
    2:  RC_GOV
    3:  RC_HARD
    4:  RC_AUDIT
    5:  [RC_EXEC, RC_RUNTIME, RC_SAGA]
    6:  RC_NET
    7:  RC_DATA
    8:  RC_ECON
    9:  RC_VERSION
  
  conflict_rule:
    deny_wins: true
    formal: "ALLOW ∩ DENY = DENY"
    vi: >
      Khi conflict ALLOW vs DENY → DENY thắng.
      Fail-safe: an toàn hơn fail-open.
    rationale: "Security principle: least privilege, deny by default"
  
  ambiguity_rule:
    condition: "Hai branches conflict nhưng cùng precedence"
    action: "ABORTED(INVARIANT_VIOLATED)"
    log_conflict: true
    emit_conflict_evidence: true    # Ghi vào Poly Ledger
    escalate_to: RC_L3
    vi: "Ambiguity = không chấp nhận. Escalate để resolve."
  
  composite_resolution_algorithm:
    step_1: "Collect tất cả ALLOW/DENY decisions từ tất cả branches"
    step_2: "Nếu bất kỳ DENY nào → composite = DENY"
    step_3: "Nếu tất cả ALLOW → composite = ALLOW"
    step_4: "Nếu conflict tại cùng precedence → ABORTED + escalate"
    step_5: "Emit conflict_log entry cho mọi conflict (dù DENY đã win)"
  
  exception_rc_audit:
    rule: "RC.AUDIT failure không abort composite"
    reason: "Audit observation không nên block execution"
    behavior: "Log failure, continue, emit warning evidence"
```

---

## III. Full RC Branch Mapping (12 Branches — Amended)

### III.1 RC.GOV — Governance Branch

```yaml
RC_GOV:
  fully_qualified: "RC://model.rc.gov.v1"
  vi: "Branch quản trị — định nghĩa chính sách và cấu trúc hệ thống"
  
  dimensions: [governance, versioning]
  
  controls:
    policy_definition:    "Định nghĩa quy tắc cho toàn bộ hệ thống"
    structural_mutation:  "Thay đổi cấu trúc RC fabric"
    protocol_upgrade:     "Nâng cấp giao thức"
  
  may_spawn: [RC_AUTH, RC_IDENTITY, RC_EXEC, RC_VERSION]
  
  spawn_ceiling_check:
    rule: "spawned.authority_mask ⊆ RC_GOV.authority_mask"
    enforcement: RCME
  
  dependencies_required: []   # Root governance — không có mandatory deps
  
  forbidden:
    - "RC_GOV cannot execute computation directly"
    - "RC_GOV cannot mutate RC_ECON without RC_AUTH approval"
  
  invariants:
    - "Mọi policy change phải có parent_rc reference"
    - "Protocol upgrade phải có RC_VERSION reference"
```

### III.2 RC.EXEC — Execution Branch

```yaml
RC_EXEC:
  fully_qualified: "RC://model.rc.exec.v1"
  vi: "Branch thực thi — deterministic computation"
  
  dimensions: [execution, runtime]
  
  controls:
    deterministic_build:          "Produce deterministic build artifacts"
    state_transition_execution:   "Execute state transitions"
  
  must_reference: [RC_AUTH]    # Execution phải có Authority
  
  dependencies_required:
    RC_AUTH: MANDATORY
    RC_RUNTIME: RECOMMENDED
  
  execution_class_required: true   # Phải khai báo execution_class
  energy_limit_required: true
  
  forbidden:
    - "Self-modify authority_mask"
    - "Direct ledger write (chỉ qua RC.AUDIT)"
```

### III.3 RC.ECON — Economy Branch (Safety Bounds Added)

```yaml
RC_ECON:
  fully_qualified: "RC://model.rc.econ.v1"
  vi: "Branch kinh tế — reward, stake, slash rules"
  
  dimensions: [economy, audit]
  
  controls:
    reward_rule:  "Quy tắc phân phối reward"
    stake_rule:   "Quy tắc staking"
    slash_rule:   "Quy tắc slash (phạt)"
  
  interacts_with: [RC_EXEC, RC_GOV, RC_AUTH]
  
  dependencies_required:
    RC_AUTH: MANDATORY    # v1.1: phải verify identity của reward recipient
    RC_AUDIT: MANDATORY   # v1.1: economy operations phải audit-logged
  
  safety_bounds:          # v1.1 — CSA amendment M4
    reward_rule:
      max_per_execution: "declared_in_rc_yaml — required field"
      max_per_epoch: "declared_in_rc_yaml — required field"
      overflow_behavior: SATURATE
      vi: "Không thể reward nhiều hơn khai báo. Overflow → saturate tại max."
    
    stake_rule:
      min_stake: "declared_in_rc_yaml"
      max_stake: "declared_in_rc_yaml"
    
    slash_rule:
      max_slash_percentage: "declared_in_rc_yaml"
      ceiling: 100    # Không thể slash quá 100%
      minimum_residual: "declared_in_rc_yaml — bảo vệ tài sản cuối"
      vi: "Slash không thể phá hủy hoàn toàn — minimum_residual được bảo vệ"
    
    rate_limiting:
      epoch_window: "declared_in_rc_yaml"
      max_ops_per_epoch: "declared_in_rc_yaml"
  
  forbidden:
    - "Mint tokens ngoài declared reward_rule"
    - "Slash quá max_slash_percentage"
    - "Economy operation không có RC_AUDIT evidence"
```

### III.4 RC.AUTH — Authority Branch

```yaml
RC_AUTH:
  fully_qualified: "RC://model.rc.auth.v1"
  vi: "Branch authority — role binding, mask enforcement, delegation"
  
  dimensions: [authority]
  
  controls:
    role_binding:       "Gán role cho actors"
    mask_enforcement:   "Enforce authority_mask tại execution"
    delegation_chain:   "Manage delegation"
  
  dependencies_required:
    RC_IDENTITY: MANDATORY   # v1.1: AUTH cần resolved identity trước
  
  critical_rule:
    vi: "RC.AUTH phải luôn được evaluate TRƯỚC RC.EXEC trong composite"
    formal: "precedes(RC_AUTH, RC_EXEC) in execution order"
  
  delegation_rules:
    requires_new_rc: true
    ceiling: "delegated.scopes ⊆ delegator.scopes"
    max_depth: "declared_in_authority_mask.max_delegation_depth"
  
  forbidden:
    - "Grant scope không có trong parent RC"
    - "Self-escalation"
    - "Bypass RC.IDENTITY check"
```

### III.5 RC.IDENTITY — Identity Branch (NEW v1.1)

```yaml
RC_IDENTITY:
  fully_qualified: "RC://model.rc.identity.v1"
  vi: "Branch identity — DID resolution, biometric, actor lifecycle"
  added_in: "v1.1 — CSA amendment M6"
  
  dimensions: [identity, data]
  
  controls:
    did_resolution:
      vi: "Resolve DID → actor profile"
      output: "ActorProfile với verified claims"
    
    biometric_attestation:
      vi: "Bind biometric → DID"
      required_for: "Human actors trong high-security contexts"
    
    actor_lifecycle:
      vi: "Create / suspend / revoke actor identity"
      operations: [CREATE, SUSPEND, REACTIVATE, REVOKE]
    
    delegation_chain_verify:
      vi: "Verify chain of identity claims"
  
  must_precede: [RC_AUTH]   # Critical ordering constraint
  
  dependencies_required: []  # Foundation layer — no mandatory deps
  
  tee_required: true
  vi_note: >
    RC.IDENTITY là foundation của mọi Authority decision.
    Không có Identity resolution → Authority model floating on unverified claims.
    Đây là lý do RC.IDENTITY được thêm vào v1.1 như P0 amendment.
```

### III.6 RC.RUNTIME — Runtime Branch

```yaml
RC_RUNTIME:
  fully_qualified: "RC://model.rc.runtime.v1"
  vi: "Branch runtime — state machine invariants, isolation policy"
  
  dimensions: [runtime, data]
  
  controls:
    state_machine_invariant: "Enforce runtime invariants"
    isolation_policy:        "Execution isolation boundaries"
  
  dependencies_required:
    RC_AUTH: RECOMMENDED
  
  binding_with:
    RC_HARD: "Runtime + Hardware = full trusted execution context"
```

### III.7 RC.DATA — Data Branch

```yaml
RC_DATA:
  fully_qualified: "RC://model.rc.data.v1"
  vi: "Branch data — artifact integrity, merkle, lineage proof"
  
  dimensions: [data, audit]
  
  controls:
    artifact_integrity: "Hash verification của artifacts"
    merkle_aggregation: "Build merkle tree của data state"
    lineage_proof:      "Prove data provenance chain"
  
  dependencies_required:
    RC_AUDIT: MANDATORY   # Data integrity evidence phải audit-logged
  
  forbidden:
    - "Mutate data without hash update"
    - "Lineage proof without parent hash reference"
```

### III.8 RC.NET — Network Branch

```yaml
RC_NET:
  fully_qualified: "RC://model.rc.net.v1"
  vi: "Branch network — message ordering, consensus, quorum"
  
  dimensions: [network]
  
  controls:
    message_ordering:       "Deterministic message sequence"
    deterministic_consensus: "Consensus algorithm execution"
    quorum_equality:        "Verify quorum thresholds"
  
  dependencies_required:
    RC_AUTH: MANDATORY   # Network actions phải authorized
  
  determinism_requirement:
    critical: true
    vi: "Network layer phải đóng góp vào determinism — không phải undermine nó"
```

### III.9 RC.HARD — Hardware Branch

```yaml
RC_HARD:
  fully_qualified: "RC://model.rc.hard.v1"
  vi: "Branch hardware — attestation binding, secure module validation"
  
  dimensions: [hardware]
  
  controls:
    attestation_binding:      "Bind hardware attestation với RC execution"
    secure_module_validation: "Validate TEE, HSM, hardware security modules"
  
  dependencies_required:
    RC_RUNTIME: MANDATORY   # Hardware binding cần runtime context
  
  precedence_note:
    vi: >
      RC.HARD có precedence 3 trong conflict resolution.
      Hardware attestation beats software claim.
      Nếu RC.HARD nói DENY → không có software claim nào override được.
```

### III.10 RC.VERSION — Versioning Branch

```yaml
RC_VERSION:
  fully_qualified: "RC://model.rc.version.v1"
  vi: "Branch versioning — protocol migration, backward compatibility"
  
  dimensions: [versioning, governance]
  
  controls:
    protocol_migration:     "Manage version transitions"
    backward_compatibility: "Enforce compatibility contracts"
  
  dependencies_required:
    RC_GOV: MANDATORY   # Version changes phải governance-authorized
  
  precedence_note:
    vi: "RC.VERSION có precedence thấp nhất — versioning không override governance"
  
  migration_model:
    coexistence_period: "declared in RC.VERSION rc_yaml"
    grace_period: "deprecated_version vẫn valid trong grace period"
    hard_cutoff: "Sau hard_cutoff → old version ABORTED"
```

### III.11 RC.AUDIT — Audit Branch (Self-Audit Protection Added)

```yaml
RC_AUDIT:
  fully_qualified: "RC://model.rc.audit.v1"
  vi: "Branch audit — replay verification, anomaly detection"
  
  dimensions: [audit]
  
  controls:
    replay_verification: "Verify execution replay correctness"
    anomaly_detection:   "Detect deviations from expected behavior"
  
  dependencies_required:
    RC_DATA: MANDATORY   # Audit cần data integrity context
  
  self_audit_protection:    # v1.1 — CSA amendment M5
    rule: "RC.AUDIT chỉ READ từ Poly Ledger — không WRITE"
    write_bypass: >
      Poly Ledger writes từ execution bypass RC.AUDIT.
      RC.AUDIT không thể suppress evidence.
    rationale: >
      Nếu RC.AUDIT có thể write → attacker compromise RC.AUDIT →
      suppress evidence → undetectable.
      RC.AUDIT là observer, không phải gatekeeper của ledger.
    
    secondary_audit_trail: "Poly Ledger append-only — RC.AUDIT đọc từ đây"
  
  failure_policy:
    abort_composite: false   # RC.AUDIT failure không abort composite
    behavior: "Log failure, continue, emit warning evidence"
    vi: "Audit failure không dừng hệ thống — chỉ log và cảnh báo"
```

### III.12 RC.SAGA — Compensation Branch (NEW v1.1)

```yaml
RC_SAGA:
  fully_qualified: "RC://model.rc.saga.v1"
  added_in: "v1.1 — CSA strategic enhancement"
  vi: "Branch compensation — distributed transaction coordination, saga pattern"
  
  dimensions: [execution, runtime, compensation]
  
  rationale: >
    Trong distributed RC execution (D-CRC, multi-branch composite),
    partial failures cần compensation mechanism chính thức.
    Two-Phase Commit không phù hợp vì yêu cầu global lock.
    Saga Pattern cho phép eventual consistency với compensation.
  
  controls:
    saga_step_definition:
      vi: "Định nghĩa các steps trong distributed transaction"
    
    compensating_action_binding:
      vi: "Mỗi step phải có compensating action"
      rule: "step_N.compensation defined → else step_N forbidden"
    
    rollback_ordering:
      vi: "Compensation thực hiện ngược chiều với execution order"
  
  saga_model: |
    saga_definition:
      steps:
        - step_id: 1
          rc_ref: "hash của RC branch thực hiện step này"
          compensating_rc_ref: "hash của RC branch compensation"
        - step_id: 2
          ...
      
      failure_handling:
        on_step_N_fail:
          action: "Execute compensations for steps 1..N-1 in reverse"
          order: REVERSE_EXECUTION_ORDER
  
  example: |
    RC.SAGA::CrossBorderTransfer:
      steps:
        1: RC.ECON::DebitSource
        2: RC.NET::TransmitFunds
        3: RC.ECON::CreditDestination
      
      compensations:
        on_step_2_fail: [RC.ECON::RefundSource]
        on_step_3_fail: [RC.NET::ReverseTransmit, RC.ECON::RefundSource]
  
  dependencies_required:
    RC_AUTH: MANDATORY
    RC_AUDIT: MANDATORY   # Tất cả saga steps phải auditable
```

---

## IV. Complete Branch Dependency Matrix

```yaml
dependency_matrix:
  vi: "Ma trận dependency đầy đủ — mọi branch phải khai báo dependencies"
  
  # Format: BRANCH: {dep: MANDATORY|RECOMMENDED|OPTIONAL}
  
  RC_IDENTITY: {}                          # Foundation — no deps
  RC_GOV:      {}                          # Root governance — no deps
  RC_AUTH:     {RC_IDENTITY: MANDATORY}
  RC_RUNTIME:  {RC_AUTH: RECOMMENDED}
  RC_HARD:     {RC_RUNTIME: MANDATORY}
  RC_EXEC:     {RC_AUTH: MANDATORY, RC_RUNTIME: RECOMMENDED}
  RC_NET:      {RC_AUTH: MANDATORY}
  RC_DATA:     {RC_AUDIT: MANDATORY}
  RC_AUDIT:    {RC_DATA: MANDATORY}
  RC_ECON:     {RC_AUTH: MANDATORY, RC_AUDIT: MANDATORY}
  RC_VERSION:  {RC_GOV: MANDATORY}
  RC_SAGA:     {RC_AUTH: MANDATORY, RC_AUDIT: MANDATORY}
  
  loading_rule:
    vi: "MANDATORY dependency missing → branch load REJECTED"
    enforcement: RCME
```

---

## V. Cross-Branch Interaction Summary

```yaml
cross_branch_interactions:
  
  allowed:
    cross_branch_reference:
      allowed: true
      must_be_hash_reference: true
      vi: "Reference = hash pointer. Không có live coupling."
  
  forbidden:
    cross_dimension_mutation:
      forbidden: true
      vi: "Branch X không thể mutate state của Branch Y"
    
    branch_override:
      forbidden: true
    
    authority_escalation_between_branches:
      forbidden: true
      enforcement: "Spawn ceiling rule"
  
  rc_graph_property:
    type: DAG
    dimensions: 12
    vi: "RC graph là DAG across all 12 dimensions"
```

---

## VI. Composite RC — Multi-Branch Execution Model

```yaml
composite_execution:
  vi: "Khi nhiều branches cùng được evaluated cho một operation"
  
  example_l2_distributed_build:
    branches: [RC_EXEC, RC_NET, RC_DATA, RC_AUTH, RC_IDENTITY, RC_AUDIT]
    order: "topological sort của dependency graph"
  
  composite_rc_id:
    formula: "BLAKE3(canonical_cbor(sorted(child_rc_ids)))"
    sorted_by: "Lexicographic order của child rc_ids"
    deterministic: true
  
  conflict_resolution: "Per Section II above"
  
  partial_failure: "Per RCME v2 Spec — Section IV"
  
  authority_model:
    composite_authority: "Intersection của all branch authority_masks"
    vi: >
      Composite chỉ có quyền mà TẤT CẢ branches đều có.
      Không phải union — là intersection.
      Fail-safe: composite authority là tập hợp nhỏ nhất.
```

---

## VII. Strategic Picture — Multi-Domain Governance Mesh

```yaml
strategic_view:
  vi: >
    Với 12 branches và conflict resolution rules,
    RC fabric trở thành:
    
    Multi-Domain Deterministic Governance Mesh
    
    Mỗi operation trong hệ thống = hợp thành từ nhiều RC branches.
    Không có một branch nào đủ mạnh để chiếm quyền kiểm soát.
    Mỗi concern được isolate trong dimension của nó.
    Conflict giữa dimensions được giải quyết deterministically.
    
    Đây là kiến trúc quyền lực phân tán nhưng có trật tự —
    không phải vô chính phủ như blockchain,
    không phải centralized như traditional enterprise.
    
    RC Governance Mesh = Constitutional Decentralization.
```

---

```yaml
footer:
  status: CANONICAL
  version: "1.1.0"
  audit_source: "RC://audit.csa.rc-root-rcme-v2.v1"
  branch_count: 12
  
  localization_notes:
    vi: "Primary — 85% Vietnamese narrative"
    zh: "Placeholder ready — dimension names and conflict rules priority for translation"
    ar: "Placeholder ready — precedence_order table needs RTL consideration"
    fr: "Placeholder ready — economy/governance terms need EU regulatory alignment"
  
  next: "RC://engine.rcme.v2.spec"
```
