# SRBE Blueprint - Alliance Intent Language v1.0
# Sand Resource Base Engine - Chi tiết Kỹ thuật

```yaml
ail_meta:
  version: "1.0.0"
  format: hybrid_md_yaml
  locale: vi-85-en-core
  domain: ros.resource-base.srb.blueprint
  era: "5"
  created: "2026-02-27"
  authority: CRD
  tags: [srbe, blueprint, technical-spec, rust, no-std]
```

---

# I. Core Module Specification

## 1.1 QCA Module (core/qca/)

### Vai trò
Parser và builder cho QCA (Queryable Content Address) - identity deterministic cho mọi resource.

```yaml
qca_module:
  path: "<space>:/e/srb/core/qca/"
  files:
    - mod.rs
    - parser.rs      # Zero-copy parsing
    - builder.rs     # Stack-allocated builder
    - types.rs       # Const structs
  
  no_std: true
  heap_allocation: false
  stack_usage: ~80 bytes
```

### QCA Format

```yaml
qca_format:
  schema: "qca:/<PX>-<QX>"
  
  px:
    length: 2_bytes
    examples:
      sn: SandNode_native
      s3: AWS_S3
      gs: Google_Cloud_Storage
      ip: IPFS
      ar: Arweave
      mn: Manifest
  
  qx:
    components:
      storage_type: 1_char      # n/u/c/m/p/f
      timestamp: 4-6_hex        # Compact epoch
      domain: 2-4_hex           # ADMT capsule
      manifest_index: 0-4_hex   # Optional
      content_hash: 10-64_hex   # SHA3 truncated
```

### Core Types (Zero-Copy)

```rust
// src/qca/types.rs
#![no_std]

pub const QCA_PREFIX: &str = "qca:/";
pub const QCA_MAX_LEN: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QcaPrefix {
    pub bytes: [u8; 2],
}

impl QcaPrefix {
    pub const SN: Self = Self { bytes: *b"sn" };
    pub const S3: Self = Self { bytes: *b"s3" };
    pub const IP: Self = Self { bytes: *b"ip" };
    // ... more providers
}

#[derive(Debug, Clone, Copy)]
pub enum StorageType {
    Native,      // 'n'
    Uri,         // 'u'
    Cid,         // 'c'
    Manifest,    // 'm'
    Part,        // 'p'
    Final,       // 'f'
}

/// Zero-copy QCA reference (no allocation)
#[derive(Debug, Clone, Copy)]
pub struct QcaRef<'a> {
    pub prefix: QcaPrefix,
    pub digest: &'a [u8],
}
```

### Parser (Zero-Copy)

```rust
// src/qca/parser.rs

pub struct QcaParser;

impl QcaParser {
    /// Parse QCA không cần allocation
    /// Input: "qca:/sn-e4a12c59a22d88f30dc7ea1f"
    pub fn parse(input: &str) -> Result<QcaRef, SrbError> {
        if !input.starts_with(QCA_PREFIX) {
            return Err(SrbError::InvalidQca);
        }
        
        let body = &input[QCA_PREFIX.len()..];
        let sep_pos = body.find('-').ok_or(SrbError::InvalidQca)?;
        
        let prefix_bytes = &body[..sep_pos];
        let digest = &body[sep_pos + 1..];
        
        let prefix = QcaPrefix::from_bytes(prefix_bytes.as_bytes())
            .ok_or(SrbError::InvalidQca)?;
        
        Ok(QcaRef { prefix, digest: digest.as_bytes() })
    }
}
```

```yaml
qca_parser:
  method: zero_copy
  allocation: none
  validation:
    - prefix_check
    - separator_check
    - digest_length_check
  performance:
    time: <1ms
    memory: 0_heap
```

---

## 1.2 Manifest Module (core/manifest/)

### Vai trò
Quản lý metadata về resource: chunks, providers, signatures, state machine.

```yaml
manifest_module:
  path: "<space>:/e/srb/core/manifest/"
  files:
    - mod.rs
    - compact.rs     # Binary format
    - verify.rs      # Signature verification
  
  serialization: postcard  # Compact binary serde
  max_chunks: 256
  max_providers: 8
```

### Manifest Schema

```rust
// src/manifest/compact.rs

use serde::{Deserialize, Serialize};
use heapless::Vec;

pub const MAX_CHUNKS: usize = 256;
pub const MAX_PROVIDERS: usize = 8;

#[derive(Debug, Serialize, Deserialize)]
pub struct CompactManifest {
    pub version: u8,
    pub state: ManifestState,
    pub content_hash: [u8; 32],
    pub size: u64,
    pub chunks: Vec<ChunkInfo, MAX_CHUNKS>,
    pub signature: [u8; 64],
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[repr(u8)]
pub enum ManifestState {
    Draft = 0,
    Pending = 1,
    Final = 2,
    Degraded = 3,
    Archived = 4,
}
```

```yaml
manifest_states:
  draft:
    description: "Đang lập kế hoạch, chưa upload"
    transitions: [pending]
  
  pending:
    description: "Upload đang tiến hành"
    transitions: [final, draft]
  
  final:
    description: "Hoàn tất, đã verify"
    transitions: [degraded, archived]
  
  degraded:
    description: "Provider lỗi, cần repair"
    transitions: [final]
  
  archived:
    description: "Đã chuyển sang cold storage"
    transitions: []
```

---

## 1.3 Path Resolver (core/path/)

### Vai trò
Mapping giữa QCA (identity) ↔ ASD path (physical location).

```yaml
path_module:
  path: "<space>:/e/srb/core/path/"
  files:
    - mod.rs
    - resolver.rs     # QCA ↔ Path bidirectional
    - layout.rs       # /ASD/SB/* constants
  
  asd_root: "/ASD"
  sb_root: "/ASD/SB"
```

### ASD Path Layout

```yaml
asd_layout:
  root: /ASD
  
  subdirs:
    RT: runtime
    SB: sandbase (unified storage)
    RB: rockbase (on-chain DA)
    CB: chainbase (ledger)
    NB: nestbase (logic container)
  
  sb_fractal: /ASD/SB/<Type>/<Mode>/<Paths?>/<Object>
  
  type_codes:
    F: File (binary/unstructured)
    S: Structured (sqlite/table)
    E: Edge (local optimized)
    K: Key-Value (Pebble/LSM)
    J: JSON/Document
    G: Graph (space/room/topic)
    C: Cells (NB-CVED)
    P: Pheromone_tables
  
  mode_codes:
    L: Local
    C: Cloud
    D: Decentralized
```

### Resolver API

```rust
// src/path/resolver.rs

pub struct PathResolver;

impl PathResolver {
    /// QCA → Path
    /// Example: qca:/sn-e4a12c → /ASD/SB/F/L/qca-sb-sn-e4a12c
    pub fn resolve<const N: usize>(
        qca_ref: &QcaRef,
        sb_type: SbType,
    ) -> Result<String<N>, SrbError> {
        let mut path = String::<N>::new();
        
        // Base: /ASD/SB
        path.push_str(SB_ROOT)?;
        path.push('/')?;
        
        // Type: F/S/E/K/J/G/C/P
        path.push(sb_type.as_char())?;
        path.push('/')?;
        
        // Mode: L/C/D
        let mode = Self::detect_mode(&qca_ref.prefix);
        path.push(mode)?;
        path.push('/')?;
        
        // QCA filename
        write!(&mut path, "qca-sb-{}-{}", 
            qca_ref.prefix.as_str(),
            core::str::from_utf8(qca_ref.digest)?
        )?;
        
        Ok(path)
    }
    
    /// Path → QCA (reverse)
    pub fn extract_qca(path: &str) -> Option<String<80>> {
        // Implementation...
    }
}
```

---

## 1.4 Storage Traits (core/storage/)

### Vai trò
Provider-agnostic interface cho mọi storage backend.

```yaml
storage_module:
  path: "<space>:/e/srb/core/storage/"
  files:
    - mod.rs
    - provider.rs    # Provider trait
    - chunk.rs       # Chunk handling
  
  pattern: trait-based
  multi_provider: true
```

### Provider Trait

```rust
// src/storage/provider.rs

pub trait StorageProvider {
    /// Read chunk by QCA
    fn read(&mut self, qca: &str, buffer: &mut [u8]) 
        -> Result<usize, SrbError>;
    
    /// Write chunk (returns QCA)
    fn write(&mut self, data: &[u8], buffer: &mut [u8]) 
        -> Result<usize, SrbError>;
    
    /// Verify chunk integrity
    fn verify(&mut self, qca: &str) 
        -> Result<bool, SrbError>;
    
    /// Get storage health (0-100)
    fn health(&self) -> u8;
}
```

```yaml
provider_trait:
  methods:
    read:
      input: [qca, buffer]
      output: bytes_read
      errors: [invalid_qca, read_failed, not_found]
    
    write:
      input: [data, buffer]
      output: qca (returned in buffer)
      errors: [write_failed, buffer_full]
    
    verify:
      input: qca
      output: bool
      note: "Hash từ QCA digest, không truyền external"
    
    health:
      output: u8 (0-100)
      note: "Used for routing priority"
```

---

## 1.5 Crypto Module (core/crypto/)

### Vai trò
Cryptographic primitives cho hashing và signing.

```yaml
crypto_module:
  path: "<space>:/e/srb/core/crypto/"
  files:
    - mod.rs
    - hash.rs        # SHA3-256
    - verify.rs      # Ed25519 verify
  
  dependencies:
    hash: tiny-keccak (no_std)
    signature: ed25519-dalek (no_std)
```

### Hash API

```rust
// src/crypto/hash.rs

use tiny_keccak::{Hasher, Sha3};

pub struct Sha3_256 {
    hasher: Sha3,
}

impl Sha3_256 {
    pub fn new() -> Self {
        Self { hasher: Sha3::v256() }
    }
    
    pub fn update(&mut self, data: &[u8]) {
        self.hasher.update(data);
    }
    
    pub fn finalize(self) -> [u8; 32] {
        let mut output = [0u8; 32];
        self.hasher.finalize(&mut output);
        output
    }
}

/// Helper
pub fn hash_bytes(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha3_256::new();
    hasher.update(data);
    hasher.finalize()
}
```

```yaml
crypto_canon:
  hash:
    algorithm: SHA3-256
    output: 32_bytes
    no_std: true
  
  signature:
    algorithm: Ed25519
    public_key: 32_bytes
    signature: 64_bytes
    verify_only: default
    sign_support: feature_flag
```

---

# II. Mod Module Specification

## 2.1 Policy Module (mod/policy/)

### Vai trò
Enforcement của business rules và constraints.

```yaml
policy_module:
  path: "<space>:/e/srb/mod/policy/"
  files:
    - mod.rs
    - enforcement.rs
    - rules.rs
  
  features:
    - size_limits
    - content_type_filter
    - rate_limiting
    - quota_management
```

### Policy Schema

```yaml
policy_schema:
  size_limits:
    max_chunk_size: 10MB
    max_total_size: 100GB
    enforce: pre_write
  
  content_type:
    allowed: [image/*, video/*, application/*]
    blocked: [application/x-executable]
  
  rate_limiting:
    writes_per_second: 100
    reads_per_second: 1000
  
  quota:
    per_user: 10GB
    per_tenant: 1TB
```

---

## 2.2 Snapshot Module (mod/snapshot/)

### Vai trò
Point-in-time snapshot của resource state.

```yaml
snapshot_module:
  path: "<space>:/e/srb/mod/snapshot/"
  trigger:
    - manual
    - scheduled
    - on_state_change
  
  format: compact_manifest
  includes:
    - qca_list
    - manifest_state
    - signature
    - timestamp
```

---

## 2.3 Audit Module (mod/audit/)

### Vai trò
Append-only audit log cho mọi operation.

```yaml
audit_module:
  path: "<space>:/e/srb/mod/audit/"
  log_format: structured_json
  
  events:
    - store
    - retrieve
    - verify
    - bind_qpid
    - bind_receipt
    - state_change
  
  fields:
    timestamp: u64
    event_type: string
    qca: string
    actor: optional_qpid
    result: success|failure
```

---

# III. Extension Plugins (x/*)

## 3.1 QIDE Plugin (x/plg-qid/)

### Vai trò
Binding QCA ↔ QPID theo contract "SRB ↔ QIDE Binding v1.0".

```yaml
qide_plugin:
  path: "<space>:/e/srb/x/plg-qid/"
  files:
    - mod.rs
    - binding.rs      # QIB creation/storage
    - qib_codec.rs    # Binary format
    - policy.rs       # Authorization
  
  contract: SMF://ros.srb.qide.binding.v1
  binding_unit: QIB (QID Binding Record)
```

### QIB Schema

```rust
#[derive(Serialize, Deserialize)]
pub struct Qib {
    pub qpid: String<64>,
    pub qca: String<80>,
    pub role: String<32>,
    pub timestamp: u64,
    pub signature: Option<[u8; 64]>,
}
```

```yaml
qib_operations:
  bind:
    input: [qpid, qca, role]
    validation:
      - qpid_exists (via QIDE)
      - qca_exists (via SRB)
      - role_authorized
    output: qib_id
    storage: _qid_bind_family
  
  list_by_qpid:
    input: qpid
    output: Vec<Qca>
  
  list_by_qca:
    input: qca
    output: Vec<Qpid>
```

---

## 3.2 ACME Plugin (x/plg-acm/)

### Vai trò
Receipt binding theo contract "SRB ↔ ACME Receipt v1.0".

```yaml
acme_plugin:
  path: "<space>:/e/srb/x/plg-acm/"
  files:
    - mod.rs
    - arb_codec.rs    # Binary format
    - receipt.rs
    - policy.rs
  
  contract: SMF://ros.srb.acme.receipt.v1
  binding_unit: ARB (ACME Resource Binding)
```

### ARB Schema

```rust
#[derive(Serialize, Deserialize)]
pub struct Arb {
    pub receipt_id: String<64>,
    pub qca: String<80>,
    pub consensus_round: u64,
    pub asc_weight_snapshot: u64,
    pub merkle_root: [u8; 32],
    pub timestamp: u64,
    pub signature: Option<[u8; 64]>,
}
```

---

## 3.3 Provider Bridges (x/*_bridge/)

### IPFS Bridge (x/ipfs_bridge/)

```yaml
ipfs_bridge:
  path: "<space>:/e/srb/x/ipfs_bridge/"
  protocol: IPFS_HTTP_API
  cid_version: CIDv1
  
  mapping:
    cid: qca:/ip-c<digest>
    multiaddr: provider_metadata
```

### S3 Bridge (x/s3_bridge/)

```yaml
s3_bridge:
  path: "<space>:/e/srb/x/s3_bridge/"
  protocol: AWS_S3_API
  
  mapping:
    bucket: provider_region
    key: deterministic_path
    etag: verification_metadata
```

---

# IV. Orchestration (orch.rs)

## 4.1 Vai trò

Macro coordinator wiring tất cả modules lại theo IPO pattern.

```yaml
orchestration:
  path: "<space>:/e/srb/orch.rs"
  pattern: IPO (Input-Process-Output)
  
  responsibilities:
    - module_wiring
    - lifecycle_management
    - error_propagation
    - event_emission
```

## 4.2 SrbEngine Structure

```rust
// src/orch.rs

pub struct SrbEngine<const N: usize> {
    // Core
    core: sandbase_core::Sandbase<N>,
    
    // Mod
    policy: SrbPolicy,
    audit: SrbAudit,
    
    // Plugins
    qide_plugin: Option<QidePlugin>,
    acme_plugin: Option<AcmePlugin>,
}

impl<const N: usize> SrbEngine<N> {
    
    /// IPO: Store resource
    pub fn store_resource(&mut self, data: &[u8]) 
        -> Result<Qca, SrbError> 
    {
        // INPUT validation
        self.policy.validate_write(data)?;
        
        // PROCESS
        let qca = self.core.store(data)?;
        
        // OUTPUT verification
        self.core.verify(&qca)?;
        
        // Emit audit event
        self.audit.log_store(&qca)?;
        
        Ok(qca)
    }
    
    /// IPO: Retrieve resource
    pub fn retrieve_resource(&mut self, qca: &Qca, buffer: &mut [u8]) 
        -> Result<usize, SrbError> 
    {
        // INPUT validation
        self.policy.validate_read(qca)?;
        
        // PROCESS
        let size = self.core.retrieve(qca, buffer)?;
        
        // OUTPUT verification
        self.core.verify(qca)?;
        
        // Emit audit event
        self.audit.log_retrieve(qca)?;
        
        Ok(size)
    }
}
```

---

# V. Deployment Profiles

```yaml
profiles:
  embedded:
    target: [cortex-m, risc-v]
    features: [local-storage, spi-flash]
    binary_size: ~50KB
    memory: 8KB_stack
  
  wasm:
    target: wasm32-unknown-unknown
    features: [alloc, ipfs-lite]
    binary_size: ~70KB
  
  cloud:
    target: x86_64-unknown-linux-gnu
    features: [std, network, all-providers]
    binary_size: ~100KB
  
  full:
    features: [qide-plugin, acme-plugin, all-bridges]
    binary_size: ~150KB
```

---

```yaml
seal:
  required: true
  signer: CRD
  date: "2026-02-27"
```
