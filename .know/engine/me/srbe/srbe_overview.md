# SRBE Overview - Alliance Intent Language v1.0
# Sand Resource Base Engine - Tổng quan Kiến trúc

```yaml
ail_meta:
  version: "1.0.0"
  format: hybrid_md_yaml
  locale: vi-85-en-core
  domain: ros.resource-base.srb
  era: "5"
  created: "2026-02-27"
  authority: CRD
  tags: [srbe, overview, architecture, ros-era5]
```

---

# I. Giới thiệu SRBE

## 1.1 Định nghĩa

**SRBE (Sand Resource Base Engine)** là macro engine thuộc **Resource Plane** trong kiến trúc ROS Era 5, chịu trách nhiệm quản lý tài nguyên nội dung với các đặc tính:

- **Identity-bound**: Mỗi resource gắn với QCA (Queryable Content Address)
- **Deterministic**: Hành vi có thể dự đoán, không có hidden state
- **Immutable-first**: Nội dung mặc định bất biến
- **Integrity-enforced**: Xác minh toàn vẹn bắt buộc
- **Provider-agnostic**: Không phụ thuộc vào nhà cung cấp cụ thể

```yaml
engine_profile:
  name: SRBE
  type: macro_engine
  layer: resource_plane
  era: "5"
  
  core_responsibilities:
    - resource_store           # Lưu trữ tài nguyên
    - resource_retrieve        # Truy xuất tài nguyên
    - integrity_verify         # Xác minh toàn vẹn
    - provider_route          # Định tuyến nhà cung cấp
    - manifest_lifecycle      # Quản lý vòng đời manifest
  
  non_responsibilities:
    - consensus_logic         # ACME
    - identity_generation     # QIDE
    - knowledge_reasoning     # HKTE
    - governance             # Canon
```

---

## 1.2 Vị trí trong ROS Era 5

```
ROS Architecture (Era 5)
│
├── Canon Layer (Governance)
│
├── Engine Layer
│   ├── QIDE (Identity)
│   ├── ACME (Consensus)
│   ├── HKTE (Knowledge)
│   └── RB (Resource Base) ◄── SRBE thuộc đây
│       ├── SRB (Sand Resource Base) ◄── Macro Engine
│       ├── FB (Flatbase)
│       └── RB-KV (Rockbase)
│
├── SDM Layer (Storage Data Memory)
│   └── sb/ (Sandbase module)
│
└── Hardware/OS Layer
```

```yaml
layer_hierarchy:
  canon:
    description: "Governance & policy"
    examples: [FAP, FEP, CLO]
  
  engine:
    description: "Business logic engines"
    srbe_position:
      parent: RB
      siblings: [FB, RB-KV]
      layer: resource_plane
  
  sdm:
    description: "Memory & storage binding"
    srbe_integration: "via SDM/sb module"
  
  hardware:
    description: "Physical layer"
    srbe_support: [embedded, wasm, cloud, bare-metal]
```

---

## 1.3 Phân tầng SRB Internal

```
SRBE (Macro Engine)
│
├── core/              # Low-level deterministic logic
│   ├── qca           # QCA parser/builder
│   ├── manifest      # Manifest codec
│   ├── path          # Path resolver
│   ├── storage       # Storage traits
│   ├── crypto        # Hash & signature
│   └── error         # Error types
│
├── mod/               # High-level features
│   ├── policy        # Policy enforcement
│   ├── snapshot      # Snapshot mode
│   ├── audit         # Append-only audit
│   └── compression   # Compression profiles
│
├── x/                 # Extension plugins
│   ├── plg-qid       # QIDE binding
│   ├── plg-acm       # ACME receipt
│   ├── ipfs_bridge   # IPFS adapter
│   ├── s3_bridge     # S3 adapter
│   └── wasm_bridge   # WASM runtime
│
└── orch.rs           # Orchestration & wiring
```

```yaml
fap_structure:
  core:
    path: "<space ha/ho/co>:/e/srb/core/*"
    stability: stable
    dependencies: []
    no_std: true
  
  mod:
    path: "<space>:/e/srb/mod/*"
    stability: stable
    dependencies: [core]
    optional_features: true
  
  x:
    path: "<space>:/e/srb/x/*"
    stability: extensible
    dependencies: [core, mod]
    plugin_system: true
  
  orch:
    path: "<space>:/e/srb/orch.rs"
    stability: stable
    dependencies: [core, mod, x]
    role: macro_coordinator
```

---

# II. Nguyên tắc Thiết kế (Design Principles)

## 2.1 Identity Canon

```yaml
identity_principles:
  qca_required: true
  qca_format: "qca:/<PX>-<QX>"
  qca_source: external_hash
  
  auto_generation:
    allowed: false
    rationale: "Identity phải deterministic và externalized"
  
  qpid_binding:
    supported: true
    engine: QIDE
    contract: "SRB ↔ QIDE Binding Contract v1.0"
```

**Ví dụ:**
```
Content: "Hello, World!"
   ↓ SHA3-256
Hash: 0xd416d35817a5bf58...
   ↓ QCA Builder
QCA: qca:/sn-ne4a12c59a22d88f30dc7ea1f
   ↓ Optional QIDE binding
QPID: qid://entity/user/alice
```

---

## 2.2 Integrity Canon

```yaml
integrity_principles:
  hash_algorithm: SHA3-256
  verify_on_write: mandatory
  verify_on_read: mandatory
  
  verification_model:
    input: QCA (contains hash anchor)
    process: compute_hash(content)
    output: bool (match or reject)
  
  no_external_hash:
    rationale: "Hash phải derive từ QCA digest, không truyền từ ngoài"
    
  tamper_detection: mandatory
  replay_protection: required
```

**Anti-pattern vs Correct pattern:**
```rust
// ❌ SAI - hash từ ngoài
fn verify(qca: &Qca, expected_hash: &[u8; 32]) -> bool

// ✅ ĐÚNG - hash từ QCA
fn verify(qca: &Qca) -> Result<bool, SrbError>
```

---

## 2.3 Deterministic Canon

```yaml
deterministic_principles:
  hidden_state: forbidden
  time_dependent_logic: false
  random_behavior: false
  
  provider_routing:
    policy: priority_order
    order:
      1: immutable_local
      2: trusted_local
      3: distributed
      4: cloud
    
    tie_breaker: health_score
    
    rationale: "Determinism > Adaptivity"
```

---

## 2.4 Immutability Canon

```yaml
immutability_principles:
  default_mode: immutable
  overwrite_default: forbidden
  silent_mutation: forbidden
  
  mutation_allowed:
    - append_only_log
    - versioned_manifest
    - explicit_snapshot
  
  deletion:
    supported: false
    rationale: "Audit trail integrity"
```

---

# III. Kiến trúc Tích hợp (Integration Architecture)

## 3.1 SRBE ↔ QIDE

```yaml
qide_integration:
  contract: "SRB ↔ QIDE Binding Contract v1.0"
  binding_unit: QIB (QID Binding Record)
  
  flow:
    - srb.store(content) → qca
    - qide.validate(qpid)
    - create_qib(qpid, qca)
    - srb.persist_qib
  
  cardinality:
    qca_to_qpid: many_to_one
    qpid_to_qca: many
  
  immutable: true
```

**Ví dụ QIB:**
```json
{
  "qpid": "qid://entity/user/alice",
  "qca": "qca:/sn-ne4a12c59a22d88f30dc7ea1f",
  "role": "author",
  "timestamp": 1735300800,
  "signature": "optional_ed25519_sig"
}
```

---

## 3.2 SRBE ↔ ACME

```yaml
acme_integration:
  contract: "SRB ↔ ACME Receipt Canon v1.0"
  binding_unit: ARB (ACME Resource Binding)
  
  flow:
    - srb.store(content) → qca
    - acme.execute_consensus(qca)
    - acme.emit_receipt → arb
    - srb.persist_arb
  
  receipt_schema:
    receipt_id: string
    qca: string
    consensus_round: u64
    asc_weight_snapshot: u64
    merkle_root: string
    signature: bytes
  
  optional: true
  deterministic_key: "hash(receipt_id || qca)"
```

---

## 3.3 SRBE ↔ HKTE

```yaml
hkte_integration:
  projection_trigger: post_store
  index_fields:
    - qca
    - qpid (if bound)
    - receipt_id (if exists)
    - content_type
    - timestamp
  
  separation: mandatory
  rationale: "HKTE không trực tiếp ghi storage"
  
  flow:
    - srb.store() → qca
    - srb.emit_projection_event()
    - hkte.index(event)
```

---

## 3.4 SRBE ↔ SDM

```yaml
sdm_integration:
  path: "<space>:/e/sdm/sb/*"
  
  responsibilities:
    sdm:
      - memory_layout
      - flash_mapping
      - wear_leveling
      - hardware_binding
    
    srb:
      - identity
      - integrity
      - routing
      - manifest
  
  boundary: clear_separation
```

---

# IV. Storage Model

## 4.1 Provider Model

```yaml
provider_types:
  local:
    - sandnode_native
    - embedded_fs
    - spi_flash
  
  cloud:
    - aws_s3
    - gcs
    - azure_blob
    - aliyun_oss
    - storj
  
  decentralized:
    - ipfs
    - arweave
    - filecoin
```

## 4.2 Manifest Model

```yaml
manifest_states:
  - Draft      # Đang lập kế hoạch
  - Final      # Đã hoàn tất
  - Sealed     # Đã niêm phong (không thay đổi)

manifest_schema:
  version: u8
  state: ManifestState
  content_hash: [u8; 32]
  size: u64
  chunks: Vec<ChunkInfo>
  signature: [u8; 64]
```

---

# V. Security Model

```yaml
security_principles:
  crypto_required: true
  
  algorithms:
    hash: SHA3-256
    signature: Ed25519
  
  verification:
    - signature_if_present
    - merkle_root
    - content_hash
  
  protection:
    - path_traversal_guard
    - replay_attack_guard
    - sandbox_enforcement
    - tamper_detection
```

---

# VI. Performance Characteristics

```yaml
performance:
  binary_size:
    core: ~50KB
    with_crypto: ~70KB
    full_features: ~100KB
  
  memory:
    stack_budget: 8KB
    heap: optional (feature-gated)
    buffer_pool: 6KB (3×2KB)
  
  latency:
    qca_generation: <10ms
    verify: <50ms
    store_1mb: <500ms (local)
  
  targets:
    - cortex-m (ARM)
    - risc-v
    - wasm32
    - x86_64
```

---

```yaml
seal:
  required: true
  signer: CRD
  date: "2026-02-27"
```
