---
# RC://model.rc.root.v1.1 — Root Abstract Specification (Amended)
# Nền tảng meta cho mọi RC branch

```yaml
header:
  id: "RC://model.rc.root.v1.1"
  intent: DECLARE_SCHEMA
  status: CANONICAL
  version: "1.1.0"
  supersedes: "RC://model.rc.root.v1"
  locale: vi-85
  i18n_ready:
    zh: true    # Mandarin — ready for translation
    ar: true    # Arabic — RTL aware
    fr: true    # French — EU regulatory context
  layer: Governance
  purpose: root_abstract_rule_contract
  amendments_from_audit:
    - "A1–A6 preserved"
    - "A7 added: temporally_bounded"
    - "rc_id formula extended: +issuer_id, +issue_epoch, +nonce"
    - "authority_mask formally specified"
    - "seal lifecycle model added"
    - "ABORTED abort_reason enum added"
    - "precondition/postcondition per transition added"
```

---

## I. Abstract Definition

<!-- i18n:vi -->
RC = **Deterministic Authority-Bound Contract Object.**

Định nghĩa bất biến: Một RC là một đối tượng hợp đồng ràng buộc quyền lực, hoạt động theo nguyên tắc deterministic, không thể biến đổi ngầm định, và có thể replay lại chính xác.
<!-- /i18n:vi -->

<!-- i18n:placeholder:zh -->
<!-- RC = 确定性权威绑定合约对象 -->
<!-- /i18n:placeholder:zh -->

<!-- i18n:placeholder:ar -->
<!-- RC = كائن العقد المرتبط بالسلطة الحتمية -->
<!-- /i18n:placeholder:ar -->

<!-- i18n:placeholder:fr -->
<!-- RC = Objet de contrat lié à l'autorité déterministe -->
<!-- /i18n:placeholder:fr -->

```yaml
rc_definition:
  formal: "RC ∈ { x | deterministic(x) ∧ authority_scoped(x) ∧ replayable(x) }"
  informal_vi: "Một RC là một hợp đồng số có hiệu lực pháp lý, được ràng buộc bởi authority, hoạt động deterministic"
```

---

## II. Axiom Set (A1–A7) — Bất Khả Xâm Phạm

Mọi RC branch phải thỏa **toàn bộ** 7 axioms. Vi phạm bất kỳ axiom nào → RC instance là INVALID và không được RCME execute.

```yaml
rc_axioms:
  
  A1_deterministic_transition:
    value: true
    formal: "∀ rc, input: execute(rc, input) = f(rc, input) — pure function"
    vi: "Cùng input + cùng RC → cùng output. Tuyệt đối không có randomness ngầm."
  
  A2_authority_scoped:
    value: true
    formal: "∀ action ∈ execute(rc): action.scope ⊆ rc.authority_mask.scopes"
    vi: "Mọi hành động trong RC phải nằm trong authority_mask đã khai báo."
  
  A3_append_only_state:
    value: true
    formal: "state(t+1) = state(t) ++ delta(t)  — no delete, no overwrite"
    vi: "State chỉ được bổ sung, không bao giờ bị xóa hay ghi đè."
  
  A4_replayable:
    value: true
    formal: "∀ rc, alr_sequence: replay(alr_sequence) → identical_output_hash"
    vi: "Có thể replay lại bất kỳ RC execution nào từ ALR và nhận kết quả giống hệt."
  
  A5_seal_required:
    value: true
    formal: "rc.status = ACTIVE → rc.seal.status = VALID"
    vi: "Không có seal hợp lệ → RC không được execute."
  
  A6_no_implicit_mutation:
    value: true
    formal: "∀ mutation m: m ∉ rc.output_schema → m is FORBIDDEN"
    vi: "Mọi thay đổi state phải được khai báo trong output schema. Không có side-effect ẩn."
  
  A7_temporally_bounded:
    value: true
    added_in: "v1.1 — CSA amendment"
    formal: |
      ∀ rc (rc.domain ≠ "GOV.L1"):
        rc.ttl ≠ PERPETUAL
        ∧ rc.hard_expiry ≠ null
    special_exception: "RC-L1 (domain=GOV.L1) là exception duy nhất — được phép PERPETUAL"
    on_expiry: "ACTIVE → ABORTED(reason: EXPIRED)"
    vi: >
      Mọi RC (trừ RC-L1) phải có TTL và hard_expiry.
      Khi hết hạn, RC tự động chuyển sang ABORTED.
      Không có RC nào được giữ authority_mask mãi mãi.
```

---

## III. Root RC Schema (Abstract — Formally Specified)

```yaml
entity:
  name: RuleContract
  abstract: true
  
  fields:
    
    rc_id:
      type: Hash256
      invariant: deterministic
      derivation: |
        rc_id = BLAKE3(
          canonical_cbor({
            domain:             string,
            version:            semver,
            input_hash:         Hash256,
            state_machine_ref:  Hash256,
            authority_mask:     AuthorityMask,
            issuer_id:          DID,          # NEW v1.1
            issue_epoch:        uint64,        # NEW v1.1 — monotonic counter
            nonce:              bytes32,       # NEW v1.1 — TEE-generated entropy
          })
        )
      rationale: >
        issuer_id: Tránh collision giữa hai issuers khác nhau với cùng parameters.
        issue_epoch: Monotonic counter (không phải wall clock) → deterministic.
        nonce: TEE entropy → không predictable, không forgeable.
    
    domain:
      type: RCDomain
      required: true
      format: "RC://<authority_did>/<domain_path>/<version>"
      examples:
        - "RC://did:era5:sovereign/gov/l1/v2.4.0"
        - "RC://did:era5:rcme/exec/transfer/v1.0.0"
    
    version:
      type: SemVer
      required: true
    
    authority_mask:
      type: AuthorityMask
      invariant: bounded_scope
      schema:                             # Formally specified — v1.1
        scopes:
          type: "Set<AoPScope>"
          allowed_values: [produce, execute, endorse, revoke, federate, read, delegate]
          max_cardinality: 6              # Không thể có ALL 7 scopes
          rationale: "Ít nhất 1 scope phải absent — least privilege"
        
        subject_filter:
          actor_types: "Set<ActorType>"   # Human | AIA | Device | System | AO
          actor_ids: "Set<DID> | Pattern"
        
        object_filter:
          rc_domains: "Set<String> | '*'"
          rc_versions: SemVerRange
        
        temporal_bound:
          valid_from: uint64              # Epoch monotonic
          valid_until: "uint64 | PERPETUAL"
          constraint: "valid_until ≤ parent_rc.authority_mask.temporal_bound.valid_until"
        
        max_delegation_depth:
          type: uint8
          default: 0
          semantic: "0 = không thể delegate"
    
    invariant_set:
      type: "List<InvariantExpression>"
      required: true
      min_length: 1
      format: "Predicate expressions evaluated by RCME"
    
    state_machine_ref:
      type: Hash256
      required: true
      points_to: "State machine definition artifact"
    
    ttl:
      type: "Duration | PERPETUAL"        # NEW v1.1
      required: true
      exception: "PERPETUAL chỉ cho domain = GOV.L1"
    
    hard_expiry:
      type: "uint64 | null"               # NEW v1.1
      semantic: "issue_epoch + ttl_in_epochs"
    
    input_hash:
      type: Hash256
      nullable: false                     # Amended — input_hash là required
      rationale: "Cần cho rc_id computation"
    
    output_hash:
      type: Hash256
      nullable: true
      set_when: "COMPLETED"
    
    parent_rc:
      type: Hash256
      nullable: true
      constraint: "Nếu không null → parent phải VALID và ACTIVE hoặc COMPLETED"
    
    seal:
      type: SealRecord              # Expanded v1.1
      schema:
        seal_id: Hash256            # hash(rc_id + issuer_key_id + issue_epoch)
        status: "VALID | REVOKED | EXPIRED | SUSPENDED"
        algorithm: "Ed25519 | ML-DSA"
        issuer_key_id: DID
        issued_epoch: uint64
        parent_seal: "Hash256 | null"
        chain_valid: bool           # All ancestors VALID
        revoked_by: "Hash256 | null"  # RC_id của RC đã revoke seal này
        revoke_cascade: bool        # Revoke parent → auto revoke children
```

---

## IV. Abstract State Machine Contract (Formally Specified)

```yaml
state_machine:
  
  states:
    CREATED:
      entry_conditions:
        - "rc_id computed và unique"
        - "seal.status = VALID"
        - "All invariants pass"
      allowed_transitions: [→ ACTIVE]
    
    ACTIVE:
      entry_conditions:
        - "From CREATED: authority_mask valid"
        - "Energy allocated"
      allowed_transitions: [→ COMPLETED, → ABORTED]
    
    COMPLETED:
      terminal: true
      entry_conditions:                   # Postcondition của transition → COMPLETED
        - "output_hash ≠ null"
        - "energy_used ≤ energy_limit"
        - "all invariants satisfied"
        - "seal applied"
        - "alr_emitted = true"
        - "authority_mask released"
    
    ABORTED:
      terminal: true
      requires: AbortReason              # v1.1: mandatory reason
      entry_conditions:
        - "abort_reason set"
        - "compensation_actions_emitted (if applicable)"
        - "alr_emitted = true"
      
      abort_reason_enum:
        EXPIRED:              "TTL exceeded"
        AUTHORITY_DENIED:     "Authority check failed"
        ENERGY_EXHAUSTED:     "AEP limit hit"
        VM_ERROR:             "RCVM execution error"
        INVARIANT_VIOLATED:   "Constraint check failed"
        EXTERNAL_CANCEL:      "Explicit cancel by authorized actor"
        PARENT_ABORTED:       "Parent RC aborted → cascade"
        ORACLE_FAILURE:       "RC-K could not provide required data"
        SEAL_INVALID:         "Seal verification failed at execution time"
        PARTIAL_FAILURE:      "Composite execution: branch K failed"
  
  transition_requirements:
    deterministic_path: true
    explicit_transitions_only: true
    terminal_states_defined: true
    abort_state_mandatory: true
    
    per_transition_spec:
      precondition:
        type: "List<Predicate>"
        semantics: "ALL must hold before transition fires"
        on_fail: "Transition rejected — ABORTED(INVARIANT_VIOLATED)"
      
      postcondition:
        type: "List<Predicate>"
        semantics: "ALL must hold after transition completes"
        on_fail: "RCME rollback + ABORTED(INVARIANT_VIOLATED)"
  
  forbidden:
    - implicit_retry:    "Không có automatic retry trong state machine"
    - hidden_transition: "Không có transition không khai báo"
    - silent_mutation:   "Không có state change không emit evidence"
```

---

## V. Authority Model (Root Canon)

```yaml
authority_model:
  scope_type: least_privilege
  escalation_allowed: false
  cross_domain_mutation: false
  delegation_requires_new_rc: true
  
  spawn_ceiling_rule:                     # v1.1 — ngăn circular authority escalation
    formal: "spawned_rc.authority_mask ⊆ parent_rc.authority_mask"
    vi: >
      RC con không thể có scope mà RC cha không có.
      Spawn = trao subset, không phải amplify.
    enforcement: "RCME verify tại spawn time — DENY nếu vi phạm"
  
  conflict_resolution_when_ambiguous:
    policy: DENY_WINS
    rationale: "Fail-safe: conflict ALLOW vs DENY → DENY"
    escalate_to: "RC-L3 nếu dispute"
```

---

## VI. Deterministic Identity Rule (v1.1 — Extended)

```yaml
identity_rule:
  
  rc_id_formula:
    algorithm: BLAKE3
    input: |
      canonical_cbor({
        domain, version, input_hash, state_machine_ref,
        authority_mask, issuer_id, issue_epoch, nonce
      })
    
    why_cbor: "CBOR có canonical encoding (RFC 8949) — không ambiguous như YAML"
    why_blake3: "Faster than SHA-256, equally secure, parallelizable"
    why_issue_epoch: "Monotonic counter, không phải wall clock — deterministic across nodes"
    why_nonce: "TEE-generated entropy — ngăn pre-computation attacks"
  
  seal_formula:
    seal_id: "BLAKE3(rc_id || issuer_key_id || issue_epoch)"
    signature: "Ed25519.Sign(seal_id, authority_private_key)"
    
  formal_invariants:
    same_inputs_same_id: "same_input ⇒ same_rc_id"
    unique_across_time: "nonce ⊕ issue_epoch ⇒ unique even with same logical content"
    tamper_evident: "any_field_change ⇒ rc_id_change ⇒ seal_invalid"
```

---

## VII. RC Lifecycle Canon

```yaml
lifecycle:
  
  canonical_transitions:
    CREATED  → ACTIVE:     "after seal verified, energy allocated"
    ACTIVE   → COMPLETED:  "after all postconditions satisfied"
    ACTIVE   → ABORTED:    "on any failure (with reason)"
  
  terminal_states:
    COMPLETED: true
    ABORTED:   true
  
  mutation_model:
    no_modified_state: true
    vi: >
      Không có trạng thái "MODIFIED".
      Mọi mutation = new RC instance với new rc_id.
      Old RC chuyển sang COMPLETED hoặc ABORTED.
      New RC ref parent_rc = old rc_id.
  
  ttl_enforcement:
    rcme_responsibility: "RCME kiểm tra hard_expiry tại mỗi execution"
    on_expiry_detected: "Emit ABORTED(EXPIRED), release authority_mask"
    background_sweep: "RCME background job sweep expired RCs mỗi epoch"
```

---

## VIII. Fractal Inheritance Model

```yaml
inheritance:
  
  rule: "Branch extends RuleContract, preserves all axioms A1–A7, specializes domain_only"
  
  allowed_specializations:
    - "Thêm fields specific cho domain"
    - "Restrict state machine (không thể add new states)"
    - "Restrict authority_mask (không thể expand scopes)"
    - "Add domain-specific invariants"
  
  forbidden_overrides:
    - "Override bất kỳ axiom A1–A7 nào"
    - "Add new lifecycle states ngoài 4 states canonical"
    - "Expand authority_mask beyond parent"
    - "Remove required fields"
  
  branch_registry:
    RC_GOV:      "RC://model.rc.gov.v1"
    RC_EXEC:     "RC://model.rc.exec.v1"
    RC_ECON:     "RC://model.rc.econ.v1"
    RC_AUTH:     "RC://model.rc.auth.v1"
    RC_IDENTITY: "RC://model.rc.identity.v1"   # NEW v1.1
    RC_RUNTIME:  "RC://model.rc.runtime.v1"
    RC_DATA:     "RC://model.rc.data.v1"
    RC_NET:      "RC://model.rc.net.v1"
    RC_HARD:     "RC://model.rc.hard.v1"
    RC_VERSION:  "RC://model.rc.version.v1"
    RC_AUDIT:    "RC://model.rc.audit.v1"
    RC_SAGA:     "RC://model.rc.saga.v1"       # NEW v1.1 — compensation pattern
```

---

## IX. Cross-RC Interaction Rules

```yaml
cross_rc_rules:
  
  parent_child:
    allowed: true
    must_reference_hash: true
    spawn_ceiling: "child.authority_mask ⊆ parent.authority_mask"
  
  sibling_mutation:
    forbidden: true
    vi: "RC anh em không thể thay đổi state của nhau"
  
  circular_reference:
    forbidden: true
    enforcement: "RCME DAG check tại load time"
  
  cross_branch_communication:
    method: "Output hash injection — sealed, normalized"
    direct_state_access: forbidden
    vi: "Branch A không biết internal state của Branch B. Chỉ nhận sealed output."
  
  graph_property:
    type: DAG
    vi: "RC graph là Directed Acyclic Graph — không có cycle, không có ambiguous path"
```

---

## X. Replay Canon

```yaml
replay_requirements:
  
  deterministic_reconstruction: true
  state_path_identical: true
  output_hash_identical: true
  
  replay_inputs:
    - "rc_id (để locate RC definition)"
    - "alr_sequence (Poly Ledger entries)"
    - "oracle_snapshots (sealed RC-K values tại thời điểm execution)"
  
  replay_validation:
    step_1: "Reconstruct RC từ rc_id → verify seal"
    step_2: "Feed alr_sequence inputs qua RCVM"
    step_3: "Compare output_hash với recorded output_hash"
    step_4: "PASS nếu identical — FAIL nếu khác"
  
  replay_fail_consequence:
    meaning: "RC implementation non-deterministic hoặc tampered"
    action: "RC instance INVALID — escalate RC.AUDIT"
```

---

## XI. RC Root Capability Dimensions

```yaml
capability_dimensions:
  - governance    # Policy definition, protocol upgrade
  - execution     # Deterministic computation
  - economy       # Reward, stake, slash
  - authority     # Role binding, mask enforcement
  - identity      # DID resolution, biometric attestation  ← NEW v1.1
  - runtime       # State machine invariants
  - data          # Artifact integrity, lineage
  - network       # Message ordering, consensus
  - hardware      # Attestation binding
  - versioning    # Protocol migration
  - audit         # Replay verification
  - compensation  # Saga pattern, rollback              ← NEW v1.1
```

---

## XII. Meta-Invariant (Civilization Layer)

```yaml
meta_invariant:
  
  primary: "no_action_outside_rc_envelope"
  vi: "Hệ thống không có hành vi ngoài hợp đồng. Mọi action đều traced về một RC instance."
  
  behavioral_contracts:                  # v1.1 — Formal temporal logic
    liveness:
      vi: "Mọi RC trong ACTIVE phải eventually complete hoặc abort"
      formal: "□(ACTIVE → ◇(COMPLETED ∨ ABORTED))"
      enforced_by: "TTL + RCME background sweep"
    
    safety:
      vi: "RC không bao giờ execute ngoài authority_mask"
      formal: "□(execute(action) → action.scope ∈ rc.authority_mask.scopes)"
      enforced_by: "RCME pre-execution check"
    
    non_interference:
      vi: "RC độc lập không ảnh hưởng nhau"
      formal: "independent(A, B) → complete(A) ⊭ state_change(B)"
      enforced_by: "Composite Isolation Law"
    
    authority_monotone_decrease:
      vi: "Authority chỉ đi xuống qua spawn chain — không bao giờ tăng"
      formal: "spawned(child, parent) → child.authority ≤ parent.authority"
      enforced_by: "RCME spawn ceiling check"
```

---

```yaml
footer:
  status: CANONICAL
  version: "1.1.0"
  audit_source: "RC://audit.csa.rc-root-rcme-v2.v1"
  
  localization_notes:
    vi: "Primary locale — 85% Vietnamese narrative"
    zh: "Placeholder comments added — translation pending"
    ar: "Placeholder comments added — RTL rendering requires separate pass"
    fr: "Placeholder comments added — EU regulatory terminology review needed"
  
  next: "RC://model.rc.capability-matrix.v1.1"
```
