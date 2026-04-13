# FAP Integration with RFN
**Fractal Alias Path - Namespace Engine-Space Topology**

---

## Executive Summary

FAP (Fractal Alias Path) là lớp namespace engine-space trong mô hình 3-plane identity. FAP cung cấp topology không gian cho các engine, hoạt động như cầu nối giữa RFN (logical feature) và RRP (physical artifact).

---

## 1. FAP Position in Three-Plane Model

```
Caller
  ↓ 
RFN (logical feature) 
  ↓ 
FAP (engine space)        ← FAP Layer
  ↓ 
RRP (physical artifact)
  ↓ 
dyloader (execution)
```

### 1.1 FAP Responsibilities

| Responsibility | Description | Implementation |
|----------------|-------------|----------------|
| Namespace Topology | Cấu trúc không gian engine | `FAP::build_namespace()` |
| Engine Discovery | Khám phá engine trong space | `FAP::discover_engines()` |
| Path Resolution | Resolve FAP paths | `FAPResolver::resolve()` |
| Cross-Space Navigation | Hỗ trợ ../, ./ traversal | `FAP::navigate()` |
| Platform Abstraction | Platform-agnostic paths | `FAP::abstract_platform()` |

---

## 2. FAP Structure and Syntax

### 2.1 FAP Path Format (v2.0)

```
<space>:/e/<partner>/<domain>/<engine>/*
```

**Components:**
- **space**: `ha`, `co`, `ho`, `go` (space identifier)
- **e**: Engine namespace (fixed)
- **partner**: `hace`, `t3c`, `partner_x`, etc. (partner identifier)
- **domain**: `me`, `ape`, `avs`, `infra`, etc. (functional domain)
- **engine**: Engine name (nkc, kernel, acme, etc.)
- **\***: Optional sub-components

### 2.2 FAP Examples (v2.0)

```yaml
hace_infrastructure:
  kernel_reh: "ha:/e/hace/infra/core/kernel/reh"
  nkc_reh: "ha:/e/hace/infra/core/nkc/reh"
  storage_ds: "ha:/e/hace/infra/core/storage/ds"
  
hace_macro_engines:
  acme_core: "ha:/e/hace/me/acme/core"
  race_engine: "ha:/e/hace/me/race/core"
  nkc_macro: "ha:/e/hace/me/nkc/core"
  
hace_ape:
  actor_processor: "ha:/e/hace/ape/actor/processor"
  
hace_avs:
  surface_layer: "ha:/e/hace/avs/surface/layer"
  
partner_engines:
  t3c_indexer: "co:/e/t3c/me/indexer/core"
  partner_x_engine: "ha:/e/partner_x/me/engine_x"
```

### 2.3 FAP Namespace Hierarchy (v2.0)

```
ha:/e/hace/                    # HACE partner namespace
├── infra/                     # Infrastructure domain
│   ├── core/
│   │   ├── kernel/
│   │   ├── nkc/
│   │   ├── storage/
│   │   └── utility/
│   ├── io/
│   │   ├── load/
│   │   ├── target/
│   │   ├── bridge/
│   │   └── resolver/
│   └── refine/
├── me/                        # Macro Engine domain
│   ├── acme/
│   ├── race/
│   ├── nkc/
│   └── [25+ macro engines]
├── ape/                       # Actor Processing Engine domain
│   └── [actor processing engines]
└── avs/                       # Surface Layer domain
    └── [surface layer engines]

co:/e/t3c/                     # T3C partner namespace
├── me/
│   └── indexer/
└── ape/

ha:/e/partner_x/               # Partner X namespace
├── me/
└── ape/
```

---

## 3. RFN → FAP Mapping

### 3.1 Mapping Algorithm

```rust
pub fn map_rfn_to_fap(rfn: &str) -> Result<FapPath, MappingError> {
    let components = parse_rfn(rfn)?;
    
    let fap = match components.mother {
        "k" => format!("ha:/e/infra/core/kernel/{}", components.domain),
        "s" => format!("ha:/e/infra/core/storage/{}", components.domain),
        "u" => format!("ha:/e/infra/core/utility/{}", components.domain),
        "a" => format!("ha:/e/me/acme/{}", components.domain),
        _ => return Err(MappingError::UnknownMother(components.mother)),
    };
    
    Ok(FapPath::new(fap))
}
```

### 3.2 Mapping Table

| RFN Pattern | FAP Path | Description |
|-------------|----------|-------------|
| `k.*` | `ha:/e/infra/core/kernel/{domain}` | Kernel mother engines |
| `s.*` | `ha:/e/infra/core/storage/{domain}` | Storage mother engines |
| `u.*` | `ha:/e/infra/core/utility/{domain}` | Utility mother engines |
| `a.*` | `ha:/e/me/acme/{domain}` | ACME macro engines |
| `rc.*` | `ha:/e/infra/core/constitution/{domain}` | Constitution engines |

### 3.3 Special Cases

```yaml
special_mappings:
  nkc_engines:
    rfn: "k.nkc.*"
    fap: "ha:/e/infra/core/nkc/{domain}"
    reason: "NKC is special kernel subsystem"
    
  race_engines:
    rfn: "a.race.*"
    fap: "ha:/e/me/race/{domain}"
    reason: "RACE is special macro engine"
    
  partner_engines:
    rfn: "partner.{engine}.*"
    fap: "ha:/e/partner_{partner}/me/{engine}/{domain}"
    reason: "Partner-specific namespace"
```

---

## 4. FAP Resolution System

### 4.1 FAP Resolver Architecture

```rust
pub trait FapResolver {
    fn resolve(&self, fap: &FapPath) -> Result<EngineHandle, ResolveError>;
    fn discover(&self, namespace: &str) -> Vec<EngineHandle>;
    fn navigate(&self, from: &FapPath, path: &str) -> Result<FapPath, NavigateError>;
}

pub struct FapResolverImpl {
    namespace_registry: NamespaceRegistry,
    engine_cache: LruCache<FapPath, EngineHandle>,
    traversal_rules: TraversalRules,
}
```

### 4.2 Resolution Pipeline

```
FAP Input
  ↓
[1] SYNTAX PARSE        → Validate FAP format
  ↓
[2] NAMESPACE LOOKUP   → Find in namespace registry
  ↓
[3] ENGINE DISCOVERY   → Locate engine instance
  ↓
[4] CACHE CHECK        → Check if already loaded
  ↓
[5] LAZY LOAD          → Load engine if needed
  ↓
[6] HANDLE RETURN      → Return engine handle
```

### 4.3 Cross-Space Navigation

```rust
impl FapResolverImpl {
    pub fn navigate(&self, from: &FapPath, path: &str) -> Result<FapPath, NavigateError> {
        match path {
            "../" => self.go_up(from),
            "./" => Ok(from.clone()),
            "./engine" => self.go_to_peer(from, "engine"),
            "/absolute/path" => self.resolve_absolute(path),
            _ => Err(NavigateError::InvalidPath(path.to_string())),
        }
    }
    
    fn go_up(&self, path: &FapPath) -> Result<FapPath, NavigateError> {
        let parent = path.parent()
            .ok_or(NavigateError::AlreadyAtRoot)?;
        Ok(parent)
    }
}
```

---

## 5. FAP → RRP Resolution

### 5.1 Platform-Agnostic to Platform-Specific

FAP là platform-agnostic, được resolve sang RRP platform-specific:

```yaml
fap_rrp_mapping:
  fap: "ha:/e/infra/core/nkc/reh"
  
  platform_targets:
    wasm32-are-hace:
      rrp: "ros/infra/target/wasm32-are-hace/core/nkc_reh.wasm"
      loader: "wasm_loader"
      
    x8664-gnu-hace:
      rrp: "ros/infra/target/x8664-gnu-hace/core/nkc_reh.so"
      loader: "native_loader"
      
    are-native:
      rrp: "ros/infra/target/are-native/core/nkc_reh.native"
      loader: "direct_loader"
```

### 5.2 Multi-Target Support

```rust
pub fn resolve_fap_to_rrp(fap: &FapPath, target: &Target) -> Result<RrpPath, ResolveError> {
    let engine_metadata = ENGINE_REGISTRY.get(fap)?;
    
    let rrp = engine_metadata
        .targets
        .get(target)
        .ok_or(ResolveError::UnsupportedTarget(target.clone()))?
        .rrp_path
        .clone();
        
    Ok(rrp)
}
```

---

## 6. FAP Security and Access Control

### 6.1 Namespace Permissions

```yaml
namespace_permissions:
  ha:/e/infra/core/*:
    allowed_callers: ["infra_engines", "authorized_aia"]
    required_authority: "infra"
    
  ha:/e/me/*:
    allowed_callers: ["macro_engines", "partner_engines"]
    required_authority: "macro"
    
  ha:/e/partner_*/**:
    allowed_callers: ["partner_specific"]
    required_authority: "partner"
    isolation: "sandboxed"
```

### 6.2 Cross-Space Access Rules

```yaml
cross_space_rules:
  infra_to_me:
    allowed: true
    restrictions: "read_only, no_execution"
    
  me_to_infra:
    allowed: false
    reason: "privilege escalation prevention"
    
  partner_to_infra:
    allowed: "case_by_case"
    requires: "explicit_authorization"
```

---

## 7. FAP Integration with Other Systems

### 7.1 FAP + RFN Integration

```rust
pub fn resolve_rfn_via_fap(rfn: &str) -> Result<EngineHandle, ResolveError> {
    // Step 1: RFN → FAP
    let fap = map_rfn_to_fap(rfn)?;
    
    // Step 2: FAP resolution
    let resolver = FapResolverImpl::new();
    let handle = resolver.resolve(&fap)?;
    
    Ok(handle)
}
```

### 7.2 FAP + DNA Core Integration

```yaml
dna_fap_binding:
  identity_binding:
    fap: "ha:/e/infra/core/nkc/reh"
    eid: "SHA3-256:0xabc..."
    
  namespace_validation:
    dna_validates: "FAP namespace integrity"
    authority_check: "FAP matches EID authority"
    
  trust_chain:
    fap_resolves_to: "validated RRP artifact"
    dna_verifies: "artifact integrity"
```

### 7.3 FAP + Loader Integration

```rust
pub struct FapAwareLoader {
    fap_resolver: FapResolver,
    target_resolver: TargetResolver,
    dyloader: Dyloader,
}

impl FapAwareLoader {
    pub fn load_by_fap(&mut self, fap: &FapPath, target: &Target) -> Result<Executable, LoadError> {
        // Resolve FAP to RRP
        let rrp = self.fap_resolver.resolve_to_rrp(fap, target)?;
        
        // Load artifact
        let executable = self.dyloader.load(&rrp)?;
        
        Ok(executable)
    }
}
```

---

## 8. Performance and Optimization

### 8.1 Caching Strategy

```yaml
caching_layers:
  namespace_cache:
    type: "LRU"
    size: "1000 entries"
    ttl: "1 hour"
    
  engine_handle_cache:
    type: "permanent"
    invalidation: "on_engine_update"
    
  resolution_path_cache:
    type: "LRU"
    size: "100 entries"
    ttl: "30 minutes"
```

### 8.2 Lazy Loading

```rust
impl FapResolverImpl {
    pub fn resolve_lazy(&mut self, fap: &FapPath) -> Result<EngineHandle, ResolveError> {
        // Check cache first
        if let Some(handle) = self.engine_cache.get(fap) {
            return Ok(handle.clone());
        }
        
        // Lazy load engine
        let handle = self.load_engine(fap)?;
        self.engine_cache.put(fap.clone(), handle.clone());
        
        Ok(handle)
    }
}
```

---

## 9. Use Cases and Examples

### 9.1 Direct FAP Usage

```rust
// Direct FAP call (bypass RFN)
let nkc_reh = #e!("ha:/e/infra/core/nkc/reh");
let result = nkc_reh.verify(proof);
```

### 9.2 Cross-Space Navigation

```rust
// Navigate within FAP namespace
let current = FapPath::from("ha:/e/infra/core/nkc/reh");
let kernel = fap_resolver.navigate(&current, "../kernel")?;
let storage = fap_resolver.navigate(&current, "../../storage/ds")?;
```

### 9.3 Engine Discovery

```rust
// Discover all engines in namespace
let infra_engines = fap_resolver.discover("ha:/e/infra/core/*");
let macro_engines = fap_resolver.discover("ha:/e/me/*");
```

---

## 10. Migration and Compatibility

### 10.1 Migration from Direct Paths

```yaml
migration:
  from: "Direct file paths"
  to: "FAP namespace"
  
  benefits:
    - "Platform abstraction"
    - "Namespace organization"
    - "Security boundaries"
    - "Cross-space navigation"
    
  compatibility:
    - "Legacy direct paths still supported"
    - "Gradual migration path"
    - "Backward compatibility maintained"
```

---

## 11. Implementation Roadmap

### 11.1 Phase 1: Core FAP
- [ ] FAP path syntax and parsing
- [ ] Basic namespace registry
- [ ] Simple resolution algorithm
- [ ] Cross-space navigation

### 11.2 Phase 2: Integration
- [ ] RFN → FAP mapping
- [ ] FAP → RRP resolution
- [ ] DNA Core integration
- [ ] Loader integration

### 11.3 Phase 3: Advanced Features
- [ ] Caching and optimization
- [ ] Security and access control
- [ ] Multi-target support
- [ ] Performance monitoring

---

## 12. Conclusion

FAP là lớp namespace quan trọng trong mô hình 3-plane identity, cung cấp:

1. **Spatial Organization**: Cấu trúc không gian logic cho các engine
2. **Platform Abstraction**: Platform-agnostic namespace
3. **Navigation Support**: Cross-space traversal capabilities
4. **Integration Bridge**: Kết nối RFN và RRP một cách liền mạch

FAP không chỉ là namespace — nó là topology layer giúp tổ chức và quản lý hệ sinh thái engine một cách có cấu trúc và linh hoạt.