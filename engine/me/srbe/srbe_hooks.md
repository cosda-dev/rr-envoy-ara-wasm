# SRBE Modular Hooks - Alliance Intent Language v1.0
# Sand Resource Base Engine - Unified Projection Hooks

```yaml
ail_meta:
  version: "1.0.0"
  format: hybrid_md_yaml
  locale: vi-85-en-core
  domain: ros.resource-base.srb.hooks
  era: "5"
  created: "2026-02-27"
  authority: CRD
  tags: [srbe, hooks, projection, qide, hkte, acme, unified]
  
  references:
    - "AA-ROS-SRB-CANON-V1.0.0"
    - "AA-QIDE-CANON-V1.0.0"
    - "AA-ACME-CANON-V1.0.0"
    - "AA-HKTE-CANON-V1.0.0"
    - "SMF://ros.srb.qide.binding.v1"
    - "SMF://ros.srb.acme.receipt.v1"
```

---

# I. Unified Projection Model

## 1.1 Tổng quan (Overview)

```yaml
unified_projection:
  definition: |
    Cơ chế projection đồng bộ từ SRB commits sang 3 engines:
    QIDE (identity), HKTE (knowledge), ACME (consensus).
  
  principle: projection_only
  description: |
    Hook chỉ đọc và chiếu (project), không mutate SRB kernel.
    Đảm bảo authority boundary giữa các engines.
  
  characteristics:
    - deterministic: true
    - idempotent: true
    - replay_safe: true
    - kernel_immutable: true
    - order_preserved: true
```

### Kiến trúc Projection

```
┌──────────────────────────────────────────────┐
│          SRB Commit Finalized                │
│          (Trigger Event)                     │
└──────────────┬───────────────────────────────┘
               │
               ↓
┌──────────────────────────────────────────────┐
│      Unified Projection Pipeline             │
├──────────────────────────────────────────────┤
│  Phase 1: QIDE (Identity Projection)         │
│  ├─ Update QPID graph                        │
│  ├─ Materialize identity edges               │
│  └─ Deterministic rule: hash(qpid||commit)   │
├──────────────────────────────────────────────┤
│  Phase 2: HKTE (Knowledge Projection)        │
│  ├─ Extract knowledge tokens                 │
│  ├─ CRDT merge to knowledge graph            │
│  └─ Deterministic rule: hash(root||hlc)      │
├──────────────────────────────────────────────┤
│  Phase 3: ACME (Consensus Projection)        │
│  ├─ Attach consensus receipt                 │
│  ├─ Validate quorum weight                   │
│  └─ Deterministic rule: hash(receipt||weight)│
└──────────────┬───────────────────────────────┘
               │
               ↓
┌──────────────────────────────────────────────┐
│      Projection Result                       │
│      (Trusted Knowledge Graph)               │
└──────────────────────────────────────────────┘
```

---

## 1.2 Hook Contract Specification

```yaml
hook_contract:
  name: srb.unified_projection_hook
  version: "1.0.0"
  
  trigger:
    event: srb.commit.finalized
    source: SRB_Engine
    timing: post_commit
  
  execution_model:
    type: sequential_deterministic
    order: [qide, hkte, acme]
    isolation: sandbox_per_engine
    idempotency: guaranteed
  
  input_schema:
    commit_event:
      commit_id: bytes32
      slot: u64
      root_hash: bytes32
      actor_id: bytes32  # QPID in hash form
      receipt_ref: optional<bytes32>
      
    context:
      hlc_timestamp: u64
      avaty_weight: u128
      ahron_epoch: u64
  
  output_schema:
    projection_result:
      projection_id: bytes32
      status: enum[applied, skipped, conflict, receipt_invalid]
      
    index_refs:
      qide_index: optional<bytes32>
      hkte_index: optional<bytes32>
      acme_receipt: optional<bytes32>
```

---

# II. Engine Bindings (Plugin Architecture)

## 2.1 QIDE Plugin (plg-qid)

### Vai trò & Trách nhiệm

```yaml
qide_plugin:
  path: "<space>:/e/srb/x/plg-qid/"
  target: "<space>:/e/qid/x/adt-sandbase"
  
  responsibilities:
    primary:
      - qpid_graph_update
      - identity_edge_materialization
      - qib_persistence
    
    secondary:
      - actor_authorization_cache
      - identity_resolution
  
  deterministic_rule: "hash(qpid || srb_commit_id)"
  
  projection_trigger: post_store
  
  data_flow:
    input: SrbCommitEvent
    process:
      - extract_actor_qpid
      - validate_qpid_exists
      - create_or_update_qib
      - materialize_edges
    output: QideProjectionResult
```

### QIB (QID Binding Record) Schema

```yaml
qib_schema:
  version: u8
  qpid: bytes32
  qca: bytes32
  role: string_compact
  timestamp: u64
  signature: optional<bytes64>
  
  storage:
    family: "_qid_bind"
    key: deterministic_hash(qpid || qca)
    immutable: true
  
  cardinality:
    qca_to_qpid: many_to_one
    qpid_to_qca: one_to_many
```

### QIDE Projection Flow (IPO)

```yaml
qide_projection_ipo:
  
  input:
    validation:
      - commit_event_valid
      - actor_qpid_resolvable
      - qca_exists_in_srb
    
    authorization:
      - actor_can_bind
      - no_duplicate_binding
  
  process:
    steps:
      1: resolve_actor_qpid
      2: extract_qca_from_commit
      3: check_existing_qib
      4: create_qib_record
      5: materialize_graph_edge
      6: compute_projection_id
    
    deterministic_guarantee:
      rule: "Same input → same projection_id"
      key: hash(qpid || qca || slot)
  
  output:
    verification:
      - qib_persisted
      - graph_edge_materialized
      - projection_id_deterministic
    
    events:
      - qpid_bound(qpid, qca)
      - identity_edge_created(from, to)
    
    audit:
      - log_binding_event
      - record_projection_id
    
    return:
      type: QideProjectionResult
      fields:
        - projection_id: bytes32
        - qib_id: bytes32
        - status: applied|skipped|conflict
```

---

## 2.2 HKTE Plugin (plg-hkt)

### Vai trò & Trách nhiệm

```yaml
hkte_plugin:
  path: "<space>:/e/srb/x/plg-hkt/"
  target: "<space>:/e/hkt/index"
  
  responsibilities:
    primary:
      - knowledge_token_extraction
      - crdt_merge_to_knowledge_graph
      - semantic_indexing
    
    secondary:
      - topic_clustering
      - relationship_inference
  
  deterministic_rule: "hash(root_hash || hlc_timestamp)"
  
  projection_trigger: post_store
  
  data_flow:
    input: SrbCommitEvent + Content
    process:
      - extract_knowledge_tokens
      - build_crdt_operations
      - merge_with_existing_graph
      - update_semantic_index
    output: HkteProjectionResult
```

### Knowledge Token Schema

```yaml
knowledge_token:
  id: bytes32
  content_hash: bytes32
  token_type: enum[concept, relation, entity]
  embedding: optional<vector_f32>
  metadata:
    source_qca: bytes32
    source_qpid: optional<bytes32>
    hlc_timestamp: u64
    confidence: f32
  
  crdt_metadata:
    version_vector: map<replica_id, u64>
    causal_context: hlc_timestamp
```

### HKTE Projection Flow (IPO)

```yaml
hkte_projection_ipo:
  
  input:
    validation:
      - commit_event_valid
      - content_readable
      - hlc_causal_order
    
    pre_conditions:
      - index_available
      - crdt_state_loaded
  
  process:
    steps:
      1: fetch_content_by_qca
      2: extract_knowledge_tokens
      3: vectorize_if_needed
      4: build_crdt_operations
      5: merge_with_causal_check
      6: update_index
      7: compute_projection_id
    
    crdt_safety:
      - hlc_based_causal_order
      - state_based_merge
      - conflict_resolution_by_hlc
    
    deterministic_guarantee:
      rule: "Same content + HLC → same merge result"
      key: hash(content_hash || hlc)
  
  output:
    verification:
      - tokens_indexed
      - crdt_merge_completed
      - causal_order_preserved
    
    events:
      - knowledge_indexed(qca, token_count)
      - crdt_merged(version_vector)
    
    audit:
      - log_index_operation
      - record_projection_id
    
    return:
      type: HkteProjectionResult
      fields:
        - projection_id: bytes32
        - index_ref: bytes32
        - token_count: u32
        - status: applied|skipped|conflict
```

---

## 2.3 ACME Plugin (plg-acm)

### Vai trò & Trách nhiệm

```yaml
acme_plugin:
  path: "<space>:/e/srb/x/plg-acm/"
  target: "<space>:/e/acm/x/adt-sandbase"
  
  responsibilities:
    primary:
      - consensus_receipt_attachment
      - quorum_weight_validation
      - arb_persistence
    
    secondary:
      - finality_tracking
      - weight_snapshot_verification
  
  deterministic_rule: "hash(receipt_ref || avaty_weight)"
  
  projection_trigger: post_consensus
  
  data_flow:
    input: SrbCommitEvent + Receipt
    process:
      - validate_receipt_signature
      - verify_quorum_weight
      - create_arb_record
      - attach_to_qca
    output: AcmeProjectionResult
```

### ARB (ACME Resource Binding) Schema

```yaml
arb_schema:
  version: u8
  receipt_id: bytes32
  qca: bytes32
  qib: optional<bytes32>
  consensus_round: u64
  asc_weight_snapshot: u128
  merkle_root: bytes32
  timestamp: u64
  signature: bytes64
  
  storage:
    family: "_acme_receipt"
    key: deterministic_hash(receipt_id || qca)
    immutable: true
  
  validation_rules:
    - signature_valid
    - weight_above_threshold
    - round_sequential
```

### ACME Projection Flow (IPO)

```yaml
acme_projection_ipo:
  
  input:
    validation:
      - commit_event_valid
      - receipt_ref_present
      - receipt_signature_valid
    
    authorization:
      - quorum_weight_sufficient
      - round_sequential
  
  process:
    steps:
      1: fetch_receipt_by_ref
      2: verify_receipt_signature
      3: validate_quorum_weight
      4: check_round_continuity
      5: create_arb_record
      6: attach_arb_to_qca
      7: compute_projection_id
    
    consensus_safety:
      - quorum_weight_check (ASC weighted)
      - receipt_seal_verify
      - reject_if_invalid_quorum
    
    deterministic_guarantee:
      rule: "Same receipt + weight → same validation"
      key: hash(receipt_id || weight)
  
  output:
    verification:
      - receipt_valid
      - arb_persisted
      - quorum_verified
    
    events:
      - receipt_attached(qca, receipt_id)
      - consensus_finalized(round, weight)
    
    audit:
      - log_consensus_event
      - record_projection_id
    
    return:
      type: AcmeProjectionResult
      fields:
        - projection_id: bytes32
        - arb_id: bytes32
        - consensus_round: u64
        - status: applied|skipped|receipt_invalid
```

---

# III. Conflict Resolution Strategy

## 3.1 Causal Order Model

```yaml
conflict_resolution:
  strategy: causal_order_first
  
  causal_key: hlc_timestamp
  description: |
    HLC (Hybrid Logical Clock) đảm bảo causal ordering.
    Events với HLC thấp hơn được xử lý trước.
  
  tie_breaker: projection_id
  description: |
    Nếu HLC bằng nhau, dùng projection_id (deterministic hash).
  
  merge_policies:
    qide:
      strategy: last_write_wins_with_causal_check
      rule: |
        Nếu HLC mới > HLC cũ → update
        Nếu HLC bằng → compare projection_id
    
    hkte:
      strategy: crdt_merge
      rule: |
        State-based CRDT merge với causal context.
        Không có "conflict" trong nghĩa traditional,
        chỉ có merge operations.
    
    acme:
      strategy: reject_if_quorum_invalid
      rule: |
        Nếu quorum không đạt threshold → reject.
        Không retry, chỉ log error.
```

---

## 3.2 Idempotency Guarantee

```yaml
idempotency:
  requirement: mandatory
  
  mechanism: projection_id_deduplication
  
  implementation:
    - compute_projection_id_deterministic
    - check_projection_id_exists
    - skip_if_already_applied
    - log_skip_reason
  
  deterministic_key:
    qide: hash(qpid || qca || slot)
    hkte: hash(content_hash || hlc)
    acme: hash(receipt_id || qca)
  
  benefits:
    - replay_safe
    - no_duplicate_effects
    - crash_recovery_simple
```

---

# IV. Sync & Anti-Entropy

## 4.1 Event-Driven Sync

```yaml
sync_model:
  mode: event_driven
  
  transport: rc-t  # ROS Communication Transport
  
  flow:
    - srb_commit_finalized → emit_event
    - event_bus → forward_to_plugins
    - plugins → execute_projection
    - plugins → emit_result_event
  
  replay_window: 1024
  description: |
    Lưu 1024 events gần nhất cho replay.
    Nodes mới join có thể replay từ snapshot + window.
```

---

## 4.2 Anti-Entropy Mechanism

```yaml
anti_entropy:
  enabled: true
  
  mechanism: range_hash_plus_merkle
  
  description: |
    Định kỳ so sánh range hash giữa các replicas.
    Nếu khác nhau → fetch merkle tree và resolve differences.
  
  process:
    1: compute_range_hash(start_slot, end_slot)
    2: exchange_range_hash_with_peers
    3: if_mismatch_fetch_merkle_tree
    4: resolve_differences
    5: replay_missing_projections
  
  frequency: every_100_slots
  
  benefits:
    - eventual_consistency
    - detect_missing_projections
    - self_healing
```

---

# V. Security & Sandbox

## 5.1 Engine Isolation

```yaml
sandbox:
  principle: engine_isolation
  
  enforcement:
    - separate_process_space (if OS supports)
    - trait_boundary_enforcement
    - no_direct_kernel_access
  
  permissions:
    qide:
      - read: srb_commits
      - write: qid_index_only
      - forbidden: srb_kernel_mutation
    
    hkte:
      - read: srb_commits + content
      - write: hkt_index_only
      - forbidden: srb_kernel_mutation
    
    acme:
      - read: srb_commits + receipts
      - write: acm_receipt_store_only
      - forbidden: srb_kernel_mutation
```

---

## 5.2 Signature Verification

```yaml
verification:
  required_checks:
    - receipt_signature: Ed25519
    - authority_chain: QPID signature chain
    - slot_continuity: No gaps in slots
  
  seal_requirement:
    manifest: mandatory
    qib: optional
    arb: mandatory
  
  algorithm:
    signature: Ed25519
    hash: SHA3-256
```

---

# VI. Observability & Monitoring

## 6.1 Metrics

```yaml
metrics:
  performance:
    - projection_latency_ms
    - qide_projection_time
    - hkte_projection_time
    - acme_projection_time
    - total_pipeline_time
  
  reliability:
    - conflict_rate
    - receipt_validation_failure_rate
    - idempotency_skip_rate
  
  throughput:
    - projections_per_second
    - events_processed_per_second
```

---

## 6.2 Audit Trail

```yaml
audit:
  poly_ledger_anchor: true
  description: |
    Mỗi projection được ghi vào poly ledger
    để có immutable audit trail.
  
  immutable_event_log: true
  description: |
    Event log là append-only, không xóa được.
  
  log_fields:
    - projection_id
    - timestamp (HLC)
    - engine (qide|hkte|acme)
    - status
    - input_hash
    - output_hash
```

---

# VII. Projection Invariants (Bất biến)

```yaml
invariants:
  
  kernel_immutability:
    rule: "Projection không được mutate SRB kernel"
    enforcement: trait_boundary + sandbox
  
  deterministic_projection_id:
    rule: "Cùng input → cùng projection_id"
    enforcement: deterministic_hash_function
  
  idempotency:
    rule: "Apply N lần = apply 1 lần"
    enforcement: projection_id_deduplication
  
  causal_ordering:
    rule: "HLC thấp hơn được xử lý trước"
    enforcement: hlc_sort_before_processing
  
  receipt_seal_before_index:
    rule: "ACME receipt phải sealed trước khi index"
    enforcement: signature_verification_mandatory
  
  crdt_merge_safety:
    rule: "HKTE merge không phá causal order"
    enforcement: hlc_causal_check_in_merge
```

---

# VIII. Trusted Knowledge Graph Effect

```yaml
trusted_knowledge_graph:
  definition: |
    Kết quả của unified projection là một knowledge graph
    có 3 dimensions: identity (QIDE), semantic (HKTE), 
    consensus (ACME).
  
  properties:
    - identity_bound: Mỗi node có QPID
    - semantically_indexed: Có knowledge tokens
    - consensus_proven: Có receipt seal
  
  query_capabilities:
    - find_by_qpid
    - find_by_content_hash
    - find_by_consensus_round
    - traverse_identity_edges
    - traverse_knowledge_relations
  
  applications:
    - verifiable_knowledge_base
    - trust_scored_content
    - causal_reasoning
    - provenance_tracking
```

---

# IX. Plugin Development Guide

## 9.1 Trait Implementation

```rust
// Minimal plugin trait
pub trait ProjectionPlugin {
    fn name(&self) -> &str;
    
    fn project(
        &mut self,
        event: &SrbCommitEvent,
    ) -> Result<ProjectionResult, PluginError>;
    
    fn rollback(
        &mut self,
        projection_id: &[u8; 32],
    ) -> Result<(), PluginError>;
}
```

---

## 9.2 Plugin Lifecycle

```yaml
plugin_lifecycle:
  
  initialization:
    - load_config
    - connect_to_target_engine
    - verify_compatibility
    - register_with_orchestrator
  
  runtime:
    - receive_events
    - execute_projection (IPO pattern)
    - emit_result
    - handle_errors
  
  shutdown:
    - flush_pending_projections
    - close_connections
    - cleanup_resources
```

---

# X. Testing Strategy

## 10.1 Unit Tests

```yaml
unit_tests:
  scope: individual_plugins
  
  test_cases:
    - deterministic_projection_id
    - idempotency_check
    - error_handling
    - boundary_conditions
  
  mocking:
    - mock_srb_engine
    - mock_target_engine
    - mock_event_bus
```

---

## 10.2 Integration Tests

```yaml
integration_tests:
  scope: full_pipeline
  
  test_cases:
    - qide_then_hkte_then_acme_flow
    - conflict_resolution
    - replay_safety
    - anti_entropy_reconciliation
  
  test_harness:
    - deterministic_event_generator
    - state_snapshot_comparison
    - causal_order_validator
```

---

# XI. Upgrade Path

```yaml
versioning:
  current: "1.0.0"
  
  compatibility:
    plugin_api: semantic_versioning
    event_schema: backward_compatible
    projection_id: deterministic_stable
  
  migration:
    - replay_from_snapshot
    - recompute_projections_if_needed
    - verify_consistency
```

---

```yaml
seal:
  required: true
  signer: CRD
  date: "2026-02-27"
  note: "Unified projection hook canon for SRBE Era 5"
```
