# RRP Integration with RFN
**Resource Real Path - Physical Artifact Location**

---

## Executive Summary

RRP (Resource Real Path) là lớp physical artifact trong mô hình 3-plane identity. RRP cung cấp đường dẫn vật lý đến các artifact đã được compiled, đóng vai trò là điểm cuối cùng trong chuỗi phân giải từ RFN → FAP → RRP.

---

## 1. RRP Position in Three-Plane Model

```
Caller
  ↓ 
RFN (logical feature) 
  ↓ 
FAP (engine space)
  ↓ 
RRP (physical artifact)    ← RRP Layer
  ↓ 
dyloader (execution)
```

### 1.1 RRP Responsibilities

| Responsibility | Description | Implementation |
|----------------|-------------|----------------|
| Artifact Location | Định vị file vật lý | `RRP::locate_artifact()` |
| Platform Binding | Map đến platform-specific | `RRP::bind_to_platform()` |
| Integrity Verification | Verify seal và signature | `RRP::verify_integrity()` |
| Loading Interface | Cung cấp interface cho dyloader | `RRPLoader::load()` |
| Cache Management | Quản lý artifact cache | `RRPCache::manage()` |

---

## 2. RRP Structure and Format

### 2.1 RRP Path Format (v2.0)

```
t:/hace/partners/<partner>/<domain>/<engine>/<artifact>.<extension>
```

**Components:**
- **t:/hace/engine/**: Base path for HACE engine artifacts
- **partner**: `hace`, `t3c`, `partner_x`, etc. (partner identifier)
- **domain**: `me`, `ape`, `avs`, `infra`, etc. (functional domain)
- **engine**: Engine name (nkc_reh, kernel_sec, acme_core, etc.)
- **artifact**: Specific artifact name
- **extension**: File extension (.wasm, .so, .native, etc.)

### 2.2 RRP Examples by Platform (v2.0)

```yaml
wasm32_target:
  nkc_reh: "t:/hace/engine/hace/infra/core/nkc_reh.wasm"
  kernel_sec: "t:/hace/engine/hace/infra/core/kernel_sec.wasm"
  acme_core: "t:/hace/engine/hace/me/acme/core.wasm"
  t3c_indexer: "t:/hace/partners/t3c/me/indexer/core.wasm"

x8664_target:
  nkc_reh: "t:/hace/engine/hace/infra/core/nkc_reh.so"
  kernel_sec: "t:/hace/engine/hace/infra/core/kernel_sec.so"
  acme_core: "t:/hace/engine/hace/me/acme/core.so"
  t3c_indexer: "t:/hace/partners/t3c/me/indexer/core.so"

native_target:
  nkc_reh: "t:/hace/engine/hace/infra/core/nkc_reh.native"
  kernel_sec: "t:/hace/engine/hace/infra/core/kernel_sec.native"
  acme_core: "t:/hace/engine/hace/me/acme/core.native"
  t3c_indexer: "t:/hace/partners/t3c/me/indexer/core.native"
```

### 2.3 RRP Directory Structure (v2.0)

```
t:/hace/engine/
├── hace/                       # HACE partner artifacts
│   ├── infra/                  # Infrastructure domain
│   │   ├── core/
│   │   │   ├── nkc_reh.wasm
│   │   │   ├── nkc_reh.so
│   │   │   ├── nkc_reh.native
│   │   │   ├── kernel_sec.wasm
│   │   │   └── storage_ds.wasm
│   │   ├── io/
│   │   │   ├── load/
│   │   │   ├── target/
│   │   │   ├── bridge/
│   │   │   └── resolver/
│   │   └── refine/
│   ├── me/                     # Macro Engine domain
│   │   ├── acme/
│   │   │   ├── core.wasm
│   │   │   ├── core.so
│   │   │   └── core.native
│   │   ├── race/
│   │   └── nkc/
│   ├── ape/                    # Actor Processing Engine domain
│   │   └── actor/
│   └── avs/                    # Surface Layer domain
│       └── surface/
│
├── t3c/                        # T3C partner artifacts
│   ├── me/
│   │   └── indexer/
│   │       ├── core.wasm
│   │       ├── core.so
│   │       └── core.native
│   └── ape/
│
└── partner_x/                  # Partner X artifacts
    ├── me/
    └── ape/
```

---

## 3. FAP → RRP Resolution

### 3.1 Resolution Algorithm

```rust
pub fn resolve_fap_to_rrp(fap: &FapPath, target: &Target) -> Result<RrpPath, ResolveError> {
    // Extract engine information from FAP
    let engine_info = extract_engine_from_fap(fap)?;
    
    // Build RRP path based on target
    let rrp = RrpPath::new()
        .repository("ros")
        .domain("infra")
        .target(target.name())
        .engine_category(&engine_info.category)
        .engine_name(&engine_info.name)
        .extension(target.extension());
    
    Ok(rrp)
}

fn extract_engine_from_fap(fap: &FapPath) -> Result<EngineInfo, ExtractError> {
    match fap.domain() {
        "infra/core" => {
            let engine_name = fap.engine_name();
            let category = "core";
            Ok(EngineInfo { name: engine_name, category })
        },
        "me" => {
            let engine_name = fap.engine_name();
            let category = "me";
            Ok(EngineInfo { name: engine_name, category })
        },
        _ => Err(ExtractError::UnsupportedDomain(fap.domain().to_string())),
    }
}
```

### 3.2 Multi-Target Mapping Table

| FAP Path | wasm32-are-hace | x8664-gnu-hace | are-native |
|----------|----------------|----------------|------------|
| `ha:/e/infra/core/nkc/reh` | `nkc_reh.wasm` | `nkc_reh.so` | `nkc_reh.native` |
| `ha:/e/infra/core/kernel/sec` | `kernel_sec.wasm` | `kernel_sec.so` | `kernel_sec.native` |
| `ha:/e/me/acme/core` | `acme_core.wasm` | `acme_core.so` | `acme_core.native` |

---

## 4. RRP Artifact Management

### 4.1 Artifact Metadata

```yaml
artifact_metadata:
  path: "ros/infra/target/wasm32-are-hace/core/nkc_reh.wasm"
  
  identity:
    artifact_id: "SHA3-256:0xabc123..."
    engine_id: "SHA3-256:0xdef456..."
    fap_binding: "ha:/e/infra/core/nkc/reh"
    
  build_info:
    built_at: "2026-02-22T10:30:00Z"
    target: "wasm32-are-hace"
    compiler: "rustc 1.75.0"
    optimization: "release"
    
  integrity:
    content_hash: "SHA3-256:0x789abc..."
    seal_hash: "SHA3-512:0xdef789..."
    signature: "RSA-4096:0x123456..."
    
  runtime:
    entry_point: "_start"
    memory_requirements: "2MB"
    capabilities: ["memory_access", "syscall_access"]
```

### 4.2 Seal and Signature Verification

```rust
pub struct RrpIntegrityVerifier;

impl RrpIntegrityVerifier {
    pub fn verify_artifact(&self, rrp: &RrpPath) -> Result<VerificationResult, VerifyError> {
        let metadata = self.load_metadata(rrp)?;
        
        // Verify content hash
        let content_hash = self.compute_content_hash(rrp)?;
        if content_hash != metadata.integrity.content_hash {
            return Err(VerifyError::ContentHashMismatch);
        }
        
        // Verify seal
        let seal_hash = self.compute_seal_hash(&content_hash, &metadata.build_info)?;
        if seal_hash != metadata.integrity.seal_hash {
            return Err(VerifyError::SealHashMismatch);
        }
        
        // Verify signature
        if !self.verify_signature(&seal_hash, &metadata.integrity.signature)? {
            return Err(VerifyError::InvalidSignature);
        }
        
        Ok(VerificationResult::Valid)
    }
}
```

---

## 5. RRP Loading System

### 5.1 Dyloader Integration

```rust
pub struct RrpLoader {
    cache: RrpCache,
    verifier: RrpIntegrityVerifier,
    dyloader: Dyloader,
}

impl RrpLoader {
    pub fn load_artifact(&mut self, rrp: &RrpPath) -> Result<Executable, LoadError> {
        // Check cache first
        if let Some(executable) = self.cache.get(rrp) {
            return Ok(executable);
        }
        
        // Verify integrity
        self.verifier.verify_artifact(rrp)?;
        
        // Load via dyloader
        let executable = self.dyloader.load_from_path(rrp)?;
        
        // Cache the result
        self.cache.put(rrp.clone(), executable.clone());
        
        Ok(executable)
    }
    
    pub fn load_by_fap(&mut self, fap: &FapPath, target: &Target) -> Result<Executable, LoadError> {
        // Resolve FAP to RRP
        let rrp = resolve_fap_to_rrp(fap, target)?;
        
        // Load artifact
        self.load_artifact(&rrp)
    }
}
```

### 5.2 Platform-Specific Loaders

```yaml
platform_loaders:
  wasm32:
    loader: "WasmLoader"
    capabilities: ["sandboxed", "memory_limited"]
    security: "full_isolation"
    
  x8664:
    loader: "NativeLoader"
    capabilities: ["full_syscall", "direct_memory"]
    security: "process_isolation"
    
  native:
    loader: "DirectLoader"
    capabilities: ["kernel_level", "hardware_access"]
    security: "trust_based"
```

---

## 6. RRP Security Model

### 6.1 Security Layers

```yaml
security_layers:
  artifact_integrity:
    - content_hash_verification
    - seal_verification
    - signature_verification
    
  access_control:
    - path_validation
    - permission_check
    - audit_logging
    
  runtime_protection:
    - sandbox_isolation
    - capability_enforcement
    - resource_limits
```

### 6.2 Threat Mitigation

| Threat | RRP Mitigation |
|--------|----------------|
| Artifact tampering | Hash and signature verification |
| Unauthorized access | Path validation and permissions |
| Cache poisoning | Integrity verification before cache |
| Platform mismatch | Target validation |
| Resource exhaustion | Memory and capability limits |

---

## 7. RRP Performance Optimization

### 7.1 Caching Strategy

```yaml
cache_layers:
  memory_cache:
    type: "LRU"
    size: "100MB"
    ttl: "1 hour"
    items: "loaded executables"
    
  disk_cache:
    type: "persistent"
    size: "1GB"
    location: "/var/cache/ros/rrp"
    items: "verified artifacts"
    
  integrity_cache:
    type: "permanent"
    storage: "verified_hashes"
    items: "artifact integrity data"
```

### 7.2 Lazy Loading

```rust
impl RrpLoader {
    pub fn load_lazy(&mut self, rrp: &RrpPath) -> Result<LazyExecutable, LoadError> {
        // Verify integrity immediately
        self.verifier.verify_artifact(rrp)?;
        
        // Create lazy executable
        let lazy_exec = LazyExecutable::new(rrp.clone(), self.dyloader.clone());
        
        Ok(lazy_exec)
    }
}

pub struct LazyExecutable {
    rrp: RrpPath,
    dyloader: Dyloader,
    loaded: Option<Executable>,
}

impl LazyExecutable {
    pub fn call(&mut self, args: &[u8]) -> Result<Vec<u8>, CallError> {
        if self.loaded.is_none() {
            self.loaded = Some(self.dyloader.load_from_path(&self.rrp)?);
        }
        
        self.loaded.as_ref().unwrap().call(args)
    }
}
```

---

## 8. RRP Integration with Other Systems

### 8.1 RRP + DNA Core Integration

```yaml
dna_rrp_binding:
  identity_binding:
    rrp: "ros/infra/target/wasm32-are-hace/core/nkc_reh.wasm"
    eid: "SHA3-256:0xdef456..."
    
  integrity_chain:
    dna_verifies: "EID matches artifact identity"
    rrp_provides: "Physical artifact for EID"
    
  trust_flow:
    dna_eid → rrp_artifact → dyloader_execution
```

### 8.2 RRP + Target System Integration

```rust
pub struct TargetAwareRrpLoader {
    target_resolver: TargetResolver,
    rrp_loader: RrpLoader,
}

impl TargetAwareRrpLoader {
    pub fn load_for_current_target(&mut self, fap: &FapPath) -> Result<Executable, LoadError> {
        // Detect current target
        let current_target = self.target_resolver.detect_current_target()?;
        
        // Load for this target
        self.rrp_loader.load_by_fap(fap, &current_target)
    }
}
```

---

## 9. Use Cases and Examples

### 9.1 Direct RRP Loading

```rust
// Direct RRP usage (infra/internal)
let artifact = "ros/infra/target/wasm32-are-hace/core/nkc_reh.wasm";
let executable = dyloader.load(artifact)?;
let result = executable.call(proof);
```

### 9.2 FAP → RRP Loading

```rust
// Via FAP (engine internal)
let fap = FapPath::from("ha:/e/infra/core/nkc/reh");
let target = Target::detect_current()?;
let executable = rrp_loader.load_by_fap(&fap, &target)?;
let result = executable.call(proof);
```

### 9.3 Multi-Target Loading

```rust
// Load same engine for different targets
let fap = FapPath::from("ha:/e/infra/core/nkc/reh");

let wasm_executable = rrp_loader.load_by_fap(&fap, &Target::Wasm32)?;
let native_executable = rrp_loader.load_by_fap(&fap, &Target::Native)?;
```

---

## 10. RRP Governance and Compliance

### 10.1 Artifact Lifecycle

```yaml
artifact_lifecycle:
  creation:
    - compile_from_source
    - generate_metadata
    - create_seal
    - sign_artifact
    
  storage:
    - store_in_repository
    - index_by_target
    - cache_integrity_data
    
  distribution:
    - verify_before_distribute
    - track_dependencies
    - maintain_version_history
    
  deprecation:
    - mark_deprecated
    - migrate_consumers
    - archive_old_versions
```

### 10.2 Compliance Requirements

```yaml
compliance:
  security_standards:
    - "FIPS 140-2 for cryptographic operations"
    - "ISO/IEC 27001 for security management"
    
  audit_requirements:
    - "Complete artifact lifecycle audit trail"
    - "Integrity verification logs"
    - "Access control records"
    
  regulatory_compliance:
    - "Export control compliance"
    - "Digital signature requirements"
    - "Secure storage standards"
```

---

## 11. Implementation Roadmap

### 11.1 Phase 1: Core RRP
- [ ] RRP path format and parsing
- [ ] Basic artifact loading
- [ ] Integrity verification
- [ ] Dyloader integration

### 11.2 Phase 2: Platform Support
- [ ] Multi-target support
- [ ] Platform-specific loaders
- [ ] Target detection
- [ ] Cross-platform compatibility

### 11.3 Phase 3: Advanced Features
- [ ] Caching and optimization
- [ ] Security hardening
- [ ] Performance monitoring
- [ ] Governance tools

---

## 12. Conclusion

RRP là lớp physical artifact quan trọng trong mô hình 3-plane identity, cung cấp:

1. **Physical Location**: Đường dẫn vật lý đến các artifact
2. **Platform Binding**: Platform-specific artifact mapping
3. **Integrity Assurance**: Verification và sealing mechanisms
4. **Loading Interface**: Integration với dyloader system
5. **Performance Optimization**: Caching và lazy loading

RRP không chỉ là file path — nó là foundation layer đảm bảo các artifact được loaded và executed một cách an toàn và hiệu quả.