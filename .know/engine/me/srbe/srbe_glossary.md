# SRBE Glossary - Alliance Intent Language v1.0
# Sand Resource Base Engine - Thuật ngữ & Định nghĩa

```yaml
ail_meta:
  version: "1.0.0"
  format: hybrid_md_yaml
  locale: vi-85-en-core
  domain: ros.resource-base.srb.glossary
  era: "5"
  created: "2026-02-27"
  authority: CRD
  tags: [srbe, glossary, terms, definitions]
```

---

# I. Core Concepts (Khái niệm Cốt lõi)

## A. Engines & Layers

```yaml
term: SRBE
  acronym: Sand Resource Base Engine
  vietnamese: Động cơ Tài nguyên Cát
  type: macro_engine
  layer: resource_plane
  description: |
    Macro engine quản lý tài nguyên nội dung với identity-bound, 
    deterministic, immutable-first principles trong ROS Era 5.
  
  responsibilities:
    - Lưu trữ tài nguyên (resource_store)
    - Truy xuất tài nguyên (resource_retrieve)
    - Xác minh toàn vẹn (integrity_verify)
    - Định tuyến nhà cung cấp (provider_route)
    - Quản lý vòng đời manifest (manifest_lifecycle)
  
  related_terms: [RB, SRB, Sandbase, Resource_Plane]
```

```yaml
term: RB
  acronym: Resource Base
  vietnamese: Cơ sở Tài nguyên
  type: abstraction_layer
  description: |
    Lớp trừu tượng cấp cao nhất cho resource management trong ROS.
    RB có 3 implementation: SRB (Sand), FB (Flat), RB-KV (Rockbase).
  
  children:
    - SRB: Hybrid storage (multi-provider)
    - FB: Flatbase (single-provider optimized)
    - RB-KV: Rockbase (on-chain DA)
```

```yaml
term: SRB
  acronym: Sand Resource Base
  vietnamese: Cơ sở Tài nguyên Cát
  type: macro_engine
  description: |
    Implementation của RB dành cho hybrid DeStorage. 
    Hỗ trợ local + cloud + decentralized providers.
  
  alias: SRBE
  parent: RB
  path: "<space>:/e/srb/"
```

```yaml
term: SDM
  acronym: Storage Data Memory
  vietnamese: Bộ nhớ Dữ liệu Lưu trữ
  type: integration_layer
  description: |
    Lớp tích hợp giữa SRBE (logic) và hardware/OS (physical).
    Xử lý memory layout, flash mapping, wear leveling.
  
  path: "<space>:/e/sdm/sb/*"
  responsibilities:
    - Memory layout allocation
    - Flash block mapping
    - Wear leveling
    - Hardware binding
```

---

## B. Identity System

```yaml
term: QCA
  acronym: Queryable Content Address
  vietnamese: Địa chỉ Nội dung Truy vấn được
  type: identity_format
  
  format: "qca:/<PX>-<QX>"
  
  components:
    PX:
      name: Provider Prefix
      length: 2_bytes
      examples: [sn, s3, gs, ip, ar, mn]
    
    QX:
      name: QPID Digest
      components:
        - storage_type (1 char)
        - timestamp (4-6 hex)
        - domain (2-4 hex)
        - manifest_index (0-4 hex)
        - content_hash (10-64 hex)
  
  properties:
    - deterministic
    - content_bound
    - self_describing
    - queryable
  
  examples:
    - "qca:/sn-ne4a12c59a22d88f30dc7ea1f"
    - "qca:/s3-u47a03ff7c0ec87dbe3"
    - "qca:/ip-c6b77abd902fa7e1c53"
```

```yaml
term: QPID
  acronym: Queryable Persistent Identity
  vietnamese: Danh tính Bền vững Truy vấn được
  type: identity_format
  engine: QIDE
  
  description: |
    Entity identity (không phải content identity).
    Quản lý bởi QIDE engine, không phải SRBE.
  
  format: "qid://entity/{type}/{id}"
  
  examples:
    - "qid://entity/user/alice"
    - "qid://entity/org/acme"
    - "qid://entity/device/sensor-01"
  
  relation_to_qca: |
    Một QPID có thể bind với nhiều QCA thông qua QIB.
```

```yaml
term: QIB
  acronym: QID Binding Record
  vietnamese: Bản ghi Liên kết QID
  type: binding_record
  
  purpose: |
    Liên kết giữa QPID (entity identity) và QCA (content identity).
  
  schema:
    qpid: string
    qca: string
    role: string
    timestamp: u64
    signature: optional
  
  cardinality:
    qca_to_qpid: many_to_one
    qpid_to_qca: many
  
  immutable: true
  storage_family: "_qid_bind"
  
  contract: "SMF://ros.srb.qide.binding.v1"
```

```yaml
term: ARB
  acronym: ACME Resource Binding
  vietnamese: Liên kết Tài nguyên ACME
  type: binding_record
  
  purpose: |
    Liên kết QCA với ACME consensus receipt.
  
  schema:
    receipt_id: string
    qca: string
    consensus_round: u64
    asc_weight_snapshot: u64
    merkle_root: bytes
    timestamp: u64
    signature: optional
  
  deterministic_key: "hash(receipt_id || qca)"
  storage_family: "_acme_receipt"
  
  contract: "SMF://ros.srb.acme.receipt.v1"
```

---

## C. Storage Concepts

```yaml
term: Manifest
  vietnamese: Bản kê khai
  type: metadata_structure
  
  description: |
    Metadata về resource: chunks, providers, signatures, state.
    Manifest là canonical source of truth, không phải database.
  
  states:
    - Draft: Đang lập kế hoạch
    - Pending: Upload đang tiến hành
    - Final: Hoàn tất, đã verify
    - Degraded: Provider lỗi, cần repair
    - Archived: Đã chuyển sang cold storage
  
  format: compact_binary (postcard serialization)
  
  fields:
    version: u8
    state: ManifestState
    content_hash: [u8; 32]
    size: u64
    chunks: Vec<ChunkInfo>
    signature: [u8; 64]
```

```yaml
term: Provider
  vietnamese: Nhà cung cấp
  type: storage_backend
  
  description: |
    Storage backend implementation. SRBE là provider-agnostic.
  
  categories:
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
  
  trait_interface: StorageProvider
  
  methods:
    - read(qca, buffer) -> Result<usize>
    - write(data, buffer) -> Result<usize>
    - verify(qca) -> Result<bool>
    - health() -> u8
```

```yaml
term: Chunk
  vietnamese: Khối dữ liệu
  type: data_unit
  
  description: |
    Đơn vị phân chia của resource lớn. 
    Mỗi chunk có hash riêng và có thể lưu trên nhiều providers.
  
  max_size: 10MB (policy configurable)
  
  fields:
    index: u16
    hash: [u8; 32]
    size: u32
    providers: Vec<ProviderRef>
```

---

# II. Design Principles (Nguyên tắc Thiết kế)

```yaml
term: Deterministic
  vietnamese: Xác định
  type: principle
  
  description: |
    Hành vi có thể dự đoán, không phụ thuộc vào hidden state 
    hay random factors.
  
  requirements:
    - no_hidden_state: true
    - time_dependent_logic: false
    - random_behavior: false
  
  examples:
    - "Cùng input → cùng output"
    - "Provider routing theo priority order"
    - "Không có auto ID generation"
```

```yaml
term: Identity-bound
  vietnamese: Gắn với danh tính
  type: principle
  
  description: |
    Mỗi resource phải có identity (QCA) deterministic từ content.
    Identity không được auto-generate, phải externalized.
  
  requirements:
    - qca_required: true
    - qca_from_hash: true
    - no_auto_id: true
```

```yaml
term: Immutable-first
  vietnamese: Bất biến ưu tiên
  type: principle
  
  description: |
    Resource mặc định là immutable. 
    Mutation chỉ được phép qua explicit operations.
  
  allowed_mutations:
    - append_only_log
    - versioned_manifest
    - explicit_snapshot
  
  prohibited:
    - overwrite_default
    - silent_mutation
    - deletion_without_audit
```

```yaml
term: Integrity-enforced
  vietnamese: Bắt buộc toàn vẹn
  type: principle
  
  description: |
    Verification bắt buộc trên cả read và write.
    Hash phải derive từ QCA, không từ external source.
  
  requirements:
    - verify_on_write: mandatory
    - verify_on_read: mandatory
    - hash_from_qca: true
  
  algorithm: SHA3-256
```

```yaml
term: Provider-agnostic
  vietnamese: Không phụ thuộc nhà cung cấp
  type: principle
  
  description: |
    SRBE không phụ thuộc vào provider cụ thể.
    Có thể chuyển đổi, thêm, bớt providers mà không ảnh hưởng logic.
  
  implementation: trait-based
  benefits:
    - no_vendor_lock_in
    - easy_migration
    - multi_provider_redundancy
```

---

# III. Architecture Patterns (Mẫu Kiến trúc)

```yaml
term: IPO
  acronym: Input-Process-Output
  vietnamese: Nhập-Xử lý-Xuất
  type: pattern
  
  description: |
    Pattern chuẩn cho mọi operation trong SRBE.
  
  stages:
    input:
      - validation
      - authorization
      - policy_check
      - resource_allocation
    
    process:
      - core_logic
      - state_mutation
      - provider_interaction
    
    output:
      - verification
      - event_emission
      - audit_logging
      - cleanup
  
  benefits:
    - clear_separation
    - easy_testing
    - audit_trail
    - error_recovery
```

```yaml
term: Hook
  vietnamese: Móc nối
  type: pattern
  
  description: |
    Extension point cho custom logic tại các điểm trong lifecycle.
  
  hook_points:
    - pre_store
    - post_store
    - pre_retrieve
    - post_retrieve
    - on_verify
    - on_error
  
  built_in_hooks:
    - HkteProjectionHook
    - QideBindingHook
    - AcmeReceiptHook
  
  interface: SrbHook_trait
```

```yaml
term: Event_Bus
  vietnamese: Bus Sự kiện
  type: pattern
  
  description: |
    Pub-sub pattern cho event notification.
  
  events:
    - ResourceStored
    - ResourceRetrieved
    - ResourceVerified
    - QpidBound
    - ReceiptBound
    - ProviderDegraded
    - ErrorOccurred
  
  handlers: Vec<Box<dyn_EventHandler>>
```

---

# IV. Integration Contracts (Hợp đồng Tích hợp)

```yaml
term: SRBE_QIDE_Contract
  full_name: "SRB ↔ QIDE Binding Contract v1.0"
  id: SMF://ros.srb.qide.binding.v1
  type: integration_contract
  
  participants:
    srb:
      role: resource_engine
      path: "<space>:/e/srb/x/plg-qid"
    
    qide:
      role: identity_engine
      path: "<space>:/e/qid/x/adt-sandbase"
  
  binding_unit: QIB
  
  operations:
    - bind(qpid, qca, role) -> Result<QibId>
    - list_by_qpid(qpid) -> Vec<Qca>
    - list_by_qca(qca) -> Vec<Qpid>
    - verify_binding(qpid, qca) -> bool
```

```yaml
term: SRBE_ACME_Contract
  full_name: "SRB ↔ ACME Receipt Canon v1.0"
  id: SMF://ros.srb.acme.receipt.v1
  type: integration_contract
  
  participants:
    srb:
      role: resource_engine
      path: "<space>:/e/srb/x/plg-acm"
    
    acme:
      role: consensus_engine
      path: "<space>:/e/acm/x/adt-sandbase"
  
  binding_unit: ARB
  
  operations:
    - request_receipt(qca) -> Result<Arb>
    - bind_receipt(arb) -> Result<ArbId>
    - verify_receipt(qca) -> bool
    - list_receipts(qca) -> Vec<ArbId>
```

```yaml
term: SRBE_HKTE_Integration
  full_name: "SRB → HKTE Projection"
  type: integration_pattern
  
  trigger: post_store
  
  flow:
    - srb.store() -> qca
    - srb.emit_projection_event()
    - hkte.index(event)
  
  projection_fields:
    - qca
    - qpid (if bound)
    - receipt_id (if exists)
    - content_type
    - size
    - timestamp
  
  separation: mandatory
  note: "HKTE không trực tiếp ghi storage"
```

```yaml
term: SRBE_SDM_Integration
  full_name: "SRB → SDM Memory Binding"
  type: integration_pattern
  
  sdm_path: "<space>:/e/sdm/sb/*"
  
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

# V. File & Module Organization (Tổ chức Tệp & Module)

```yaml
term: FAP
  acronym: File Access Path
  vietnamese: Đường dẫn Truy cập Tệp
  type: path_convention
  
  format: "<space>:/{category}/{module}/{file}"
  
  spaces:
    ha: Home Space (user-specific)
    ho: Horizon Space (shared)
    co: Collective Space (global)
  
  categories:
    e: Engine
    d: Data
    c: Config
    l: Log
  
  examples:
    - "ha:/e/srb/core/qca.rs"
    - "ho:/e/srb/x/plg-qid/binding.rs"
    - "co:/d/manifest/qca-sb-sn-abc123.json"
```

```yaml
term: core_module
  path: "<space>:/e/srb/core/*"
  description: "Low-level deterministic logic"
  
  submodules:
    - qca: QCA parser/builder
    - manifest: Manifest codec
    - path: Path resolver
    - storage: Storage traits
    - crypto: Hash & signature
    - error: Error types
  
  characteristics:
    - no_std: true
    - no_heap: true
    - deterministic: true
```

```yaml
term: mod_module
  path: "<space>:/e/srb/mod/*"
  description: "High-level features"
  
  submodules:
    - policy: Policy enforcement
    - snapshot: Snapshot mode
    - audit: Append-only audit
    - compression: Compression profiles
  
  characteristics:
    - optional_features: true
    - depends_on: [core]
```

```yaml
term: x_module
  path: "<space>:/e/srb/x/*"
  description: "Extension plugins"
  
  plugins:
    - plg-qid: QIDE binding plugin
    - plg-acm: ACME receipt plugin
    - ipfs_bridge: IPFS adapter
    - s3_bridge: S3 adapter
    - wasm_bridge: WASM runtime
  
  characteristics:
    - extensible: true
    - plugin_system: true
    - depends_on: [core, mod]
```

```yaml
term: orch_module
  path: "<space>:/e/srb/orch.rs"
  description: "Orchestration & wiring"
  
  responsibilities:
    - module_wiring
    - lifecycle_management
    - error_propagation
    - event_emission
  
  pattern: IPO
  struct: SrbEngine<const_N>
```

---

# VI. Technical Terms (Thuật ngữ Kỹ thuật)

```yaml
term: no_std
  vietnamese: Không thư viện chuẩn
  type: rust_feature
  
  description: |
    Rust code không sử dụng standard library.
    Dành cho embedded, bare-metal, WASM.
  
  constraints:
    - no_heap_allocation (default)
    - no_dynamic_dispatch (where possible)
    - stack_only
  
  benefits:
    - small_binary_size
    - embedded_compatible
    - deterministic_memory
```

```yaml
term: Zero-copy
  vietnamese: Không sao chép
  type: optimization_pattern
  
  description: |
    Parse/process data mà không tạo copy trong memory.
    Dùng reference thay vì owned values.
  
  implementation:
    - lifetime_parameters
    - borrowed_slices
    - no_allocation
  
  example: "QcaRef<'a> vs Qca (owned)"
```

```yaml
term: Const_Generic
  vietnamese: Tham số hằng số
  type: rust_feature
  
  description: |
    Generic parameter là compile-time constant.
    Cho phép fixed-size array trong generic types.
  
  syntax: "struct Buffer<const N: usize>"
  
  usage_in_srbe:
    - "SrbEngine<const N: usize>": N providers
    - "String<const N: usize>": Fixed string buffer
    - "Vec<T, const N: usize>": Fixed vec (heapless)
```

```yaml
term: Postcard
  type: serialization_format
  
  description: |
    Compact binary serialization format for Rust.
    no_std compatible, deterministic output.
  
  features:
    - compact_size
    - no_std_support
    - serde_compatible
  
  usage: Manifest binary codec
```

---

# VII. Security Terms (Thuật ngữ Bảo mật)

```yaml
term: SHA3-256
  type: hash_algorithm
  
  description: |
    Cryptographic hash function (Keccak family).
    Output: 32 bytes (256 bits).
  
  properties:
    - collision_resistant
    - pre_image_resistant
    - avalanche_effect
  
  library: tiny-keccak (no_std)
  usage: Content hashing cho QCA
```

```yaml
term: Ed25519
  type: signature_algorithm
  
  description: |
    Elliptic curve signature scheme.
    Public key: 32 bytes, Signature: 64 bytes.
  
  properties:
    - fast_verification
    - small_keys
    - deterministic_signatures
  
  library: ed25519-dalek (no_std)
  usage: Manifest signature, QIB signature, ARB signature
```

```yaml
term: Merkle_Root
  vietnamese: Gốc Merkle
  type: cryptographic_structure
  
  description: |
    Root hash của Merkle tree.
    Chứng minh integrity của tập dữ liệu lớn.
  
  usage:
    - Manifest integrity
    - Chunk verification
    - ACME receipt proof
```

---

# VIII. Error Types (Loại Lỗi)

```yaml
term: SrbError
  type: error_enum
  
  categories:
    identity_error:
      - InvalidQca
      - InvalidPrefix
      - InvalidDigest
    
    integrity_error:
      - HashMismatch
      - VerificationFailed
      - ManifestCorrupted
    
    provider_error:
      - NoProviderAvailable
      - ReadFailed
      - WriteFailed
      - TooManyProviders
    
    manifest_error:
      - SerializationFailed
      - DeserializationFailed
    
    crypto_error:
      - InvalidPublicKey
      - InvalidSignature
      - HashFailed
    
    storage_error:
      - BufferFull
      - PathTooLong
  
  handling: explicit_propagation
  no_panic: mandatory_in_release
```

---

# IX. Performance Metrics (Chỉ số Hiệu năng)

```yaml
term: Binary_Size
  vietnamese: Kích thước nhị phân
  type: metric
  
  targets:
    core: ~50KB
    with_crypto: ~70KB
    full_features: ~100KB
  
  optimization:
    - opt_level_z
    - lto_enabled
    - strip_symbols
```

```yaml
term: Memory_Budget
  vietnamese: Ngân sách bộ nhớ
  type: metric
  
  targets:
    stack: 8KB
    heap: 0KB (default, feature-gated)
    buffer_pool: 6KB
  
  allocation: pre_allocated_fixed_pool
```

```yaml
term: Latency
  vietnamese: Độ trễ
  type: metric
  
  targets:
    qca_generation: <10ms
    verify: <50ms
    store_1mb_local: <500ms
  
  measurement: wall_clock_time
```

---

# X. Acronym Quick Reference (Tra cứu Nhanh)

```yaml
acronyms:
  SRBE: Sand Resource Base Engine
  RB: Resource Base
  SRB: Sand Resource Base
  SDM: Storage Data Memory
  QCA: Queryable Content Address
  QPID: Queryable Persistent Identity
  QIB: QID Binding Record
  ARB: ACME Resource Binding
  QIDE: Queryable Identity Engine
  ACME: Alliance Consensus Macro Engine
  HKTE: Holographic Knowledge Topology Engine
  FAP: File Access Path
  FEP: File Execution Path
  CLO: Canon Lock Object
  IPO: Input-Process-Output
  CRD: Canon Reference Document
  CVED: Cell-based Vector Embedding Database
  LSM: Log-Structured Merge
  DA: Data Availability
```

---

# XI. Related Specs (Tài liệu Liên quan)

```yaml
related_documents:
  
  canon_specs:
    - id: SMF://ros.srb.canon.v1
      title: "SRB Canon Spec v1.0"
      status: active
    
    - id: SMF://ros.srb.qide.binding.v1
      title: "SRB ↔ QIDE Binding Contract v1.0"
      status: active
    
    - id: SMF://ros.srb.acme.receipt.v1
      title: "SRB ↔ ACME Receipt Canon v1.0"
      status: active
  
  implementation_specs:
    - id: FAP://ros.srb.core
      title: "SRB Core Module Spec"
    
    - id: FAP://ros.srb.mod
      title: "SRB Mod Module Spec"
    
    - id: FAP://ros.srb.x
      title: "SRB Extension Plugin Spec"
    
    - id: FAP://ros.srb.orch
      title: "SRB Orchestration Spec"
  
  blueprints:
    - "Sandbase v1.2 Blueprint (Rust no_std)"
    - "ASD Path Layout v1.0"
    - "QCA v2.0 Specification"
```

---

```yaml
seal:
  required: true
  signer: CRD
  date: "2026-02-27"
  note: "Complete glossary for SRBE Era 5"
```
