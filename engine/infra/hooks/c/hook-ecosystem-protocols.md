# Hook Ecosystem Protocols - Consolidated Reference

```yaml
header:
  id: AIL://hace.infra.hooks.ecosystem.v1
  intent: DECLARE_SCHEMA
  status: CANONICAL
  locale: vi-85
  version: "1.0.0"
  date: 2026-03-09
  
metadata:
  purpose: "Hook ABI + FHP + FMP consolidated specification"
  source: "Extracted from CRD documents 2-5"
```

---

## Overview - The Complete Stack

```yaml
hook_ecosystem:
  layer_1_abi:
    component: "Hook ABI"
    purpose: "Binary/runtime interface"
    analogy: "Linux kernel module ABI"
    
  layer_2_protocol:
    component: "FHP (Feature Hook Protocol)"
    purpose: "Discovery & binding"
    analogy: "Service discovery in Envoy"
    
  layer_3_marketplace:
    component: "FMP (Feature Marketplace Protocol)"
    purpose: "Distribution & commerce"
    analogy: "npm registry, App Store"
```

---

## Part 1: Hook ABI (Application Binary Interface)

### 1.1 Purpose

Hook ABI định nghĩa **interface binary/runtime** để APE, Atom, và Engine có thể attach vào hookpoints.

### 1.2 ABI Contract Structure

```yaml
hook_abi_contract:
  version: "1.0"
  
  hookpoint: "royda.scheduler.before_dispatch"
  stage: "before"
  
  interface:
    input:
      type: "task"
      schema: "task.schema"
    output:
      type: "task"
      
  runtime:
    mode: "sync"
    isolation: "sandbox"
    timeout: "50ms"
```

### 1.3 ABI Interface Model

**Signature**:
```
hook(feature_context) -> result
```

**Feature Context**:
```yaml
context:
  feature: "afn:agent.chat.reply.exec"
  caller: "royda.scheduler"
  actor: "user|engine|system"
  trace_id: "0xA93F2"
  input: "..." 
  execution_metadata: "..."
  authority_context: "..."
  runtime_state: "..."
```

**Return Modes**:
```yaml
return_modes:
  pass: "Continue execution"
  modify: "Modify payload and continue"
  block: "Stop execution"
  emit: "Emit event and continue"
```

### 1.4 Hook Folder Layout

```
infra/hooks/
├── abi/
│   ├── hook.abi.schema
│   └── hook.context.schema
│   
├── runtime/
│   ├── hook.loader
│   ├── hook.executor
│   └── hook.sandbox
│   
├── registry/
│   ├── hookpoints
│   └── hook.index
│   
└── contracts/
    └── *.hook.yaml
```

### 1.5 Hookpoint Contract File Example

```yaml
# infra/hooks/contracts/royda.scheduler.before_dispatch.hook

hookpoint:
  id: "royda.scheduler.before_dispatch"
  target: "rfn:royda.scheduler.dispatch.run"
  stage: "before"
  
  interface:
    input: "task"
    output: "task"
    
  permissions:
    - "vendor"
    - "aia"
```

### 1.6 Hook Runtime Flow

```rust
fn execute(feature: &str) -> Result<()> {
    // 1. Resolve hooks
    let hooks = HRH.resolve(feature);
    
    // 2. Hook ABI validate
    for hook in &hooks {
        hook.validate_abi()?;
    }
    
    // 3. Execute hook chain
    for hook in hooks.before {
        hook.execute_sandboxed()?;
    }
    
    // 4. Execute feature
    feature.run()?;
    
    // 5. Post hooks
    for hook in hooks.after {
        hook.execute_sandboxed()?;
    }
    
    Ok(())
}
```

### 1.7 Hook Isolation

```yaml
isolation_modes:
  vm: "Virtual machine"
  container: "Docker/podman"
  wasm: "WebAssembly sandbox (recommended)"
  native: "Native process"
```

---

## Part 2: FHP (Feature Hook Protocol)

### 2.1 Purpose

FHP là **protocol layer** để engines publish, discover, bind hooks trong ecosystem.

### 2.2 Core Operations

```yaml
fhp_operations:
  publish_feature:
    description: "Đăng ký feature vào FAN"
    
  publish_hook:
    description: "Đăng ký hook vào registry"
    
  bind_hook:
    description: "Attach hook vào feature"
    
  discover_feature:
    description: "Tìm kiếm features"
    
  resolve_hooks:
    description: "Lấy hook chain cho feature"
```

### 2.3 FHP Message Schema

```yaml
fhp_message:
  version: "1.0"
  
  engine:
    id: "vendor.vector_engine"
    type: "engine"
    
  publish:
    feature:
      afn: "vector.search.query.exec"
      
    hooks:
      - id: "vendor.cache.before_query"
        target: "afn:vector.search.query.exec"
        stage: "before"
        
      - id: "vendor.metrics.after_query"
        target: "afn:vector.search.query.exec"
        stage: "after"
```

### 2.4 Feature Publish

```yaml
# FHP.publish_feature

feature:
  address: "afn:vector.search.query.exec"
  engine: "vendor.vector_engine"
  version: "v1"
  capability: ["vector_search"]
  
# Result: FAN.add_node(feature)
```

### 2.5 Hook Publish

```yaml
# FHP.publish_hook

hook:
  id: "vendor.cache.before_query"
  target: "afn:vector.search.query.exec"
  stage: "before"
  abi: "hook_abi_v1"
  
# Result: Ghi vào infra/hooks/registry
```

### 2.6 Hook Binding

```yaml
# FHP.bind_hook

bind:
  hook: "vendor.cache.before_query"
  feature: "afn:vector.search.query.exec"
  priority: 50
```

### 2.7 Hook Resolution

```rust
// Before executing feature
let hooks = FHP.resolve_hooks("afn:vector.search.query.exec")?;

// Returns:
// - core.audit.log
// - vendor.cache.before_query
// - vendor.metrics.after_query
```

### 2.8 FHP + FAN Integration

```
FHP publish → FAN graph update

afn:vector.search.query.exec
   ↑ [hook edge]
vendor.cache.before_query
```

### 2.9 FHP Security

```
Hook publish
  ↓
ARA authority check
  ↓
Registry update
```

### 2.10 FHP Transport

```yaml
transports:
  - "HTTP/REST"
  - "gRPC"
  - "SIO messages"
  - "Message bus"
  
endpoint: "royda.fhp.gateway"
```

---

## Part 3: FMP (Feature Marketplace Protocol)

### 3.1 Purpose

FMP là **marketplace layer** cho distribution, licensing, và commerce của features/hooks/engines.

### 3.2 Marketplace Objects

```yaml
marketplace_artifacts:
  feature: "RFN/AFN execution unit"
  hook: "Extension implementation"
  atom: "Compute primitive"
  ape: "Composed pipeline"
  engine: "Runtime module"
```

### 3.3 Feature Package Structure

```
feature.pkg/
├── manifest.yaml
├── features/
├── hooks/
├── atoms/
├── ape/
├── engine/
├── license/
└── signature/
```

### 3.4 Feature Manifest

```yaml
fmp_manifest:
  name: "vector.search.engine"
  publisher: "vendor.vectorlabs"
  version: "1.3.2"
  
  features:
    - "afn:vector.search.query.exec"
    - "afn:vector.search.index.exec"
    
  hooks:
    - "vendor.cache.before_query"
    - "vendor.metrics.after_query"
    
  engines:
    - "vector_engine.bin"
```

### 3.5 Publishing Flow

```
Vendor
  ↓
FMP.publish(package)
  ↓
Registry checks (signature, license, ABI compatibility)
  ↓
Ecosystem discovery
```

### 3.6 Installation Flow

```
FMP.install(feature.pkg)
  ↓
Download + verify signature
  ↓
Register features
  ↓
Update FAN
  ↓
Register hooks
```

### 3.7 Feature Discovery

```yaml
# FMP.search

query:
  capability: "vector_search"
  latency: "<50ms"
  license: "open"
  
response:
  - "vector.search.engine"
  - "vector.hybrid.search"
  - "gpu.vector.index"
```

### 3.8 Dependency Resolution

```yaml
manifest_dependencies:
  - "afn:vector.embed.encode.exec"
  - "afn:storage.object.put.exec"
  
# FMP resolver auto-installs required packages
```

### 3.9 Versioning

```
Semantic version: major.minor.patch

Example: vector.search.engine@1.3.2

Compatibility checks:
  - hook_abi version
  - engine_runtime version
  - rfn/afn version
```

### 3.10 Trust & Governance

```yaml
trust_model:
  signature: "Cryptographic signing"
  publisher_identity: "Verified identity"
  reputation: "Rating system"
  authority_policy: "ARA enforcement"
  
signature_types:
  - "cosda_signature"
  - "vendor_key"
  - "royda_root_key"
```

### 3.11 Pricing Models

```yaml
license_types:
  open: "Free, open source"
  commercial: "One-time fee"
  usage_based: "Pay per call"
  royalty: "Revenue sharing"
  
example:
  model: "usage"
  price:
    per_call: "0.0001 AEP"
```

### 3.12 Marketplace Registry

```
fmp/
├── packages/
├── index/
├── metrics/
├── publishers/
└── signatures/
```

### 3.13 FMP + FAN Integration

```
Package install
  ↓
features → FAN nodes
hooks → FAN edges
  ↓
Marketplace is source of graph expansion
```

---

## Complete Protocol Stack

```yaml
cosda_execution_stack:
  
  layer_1_addressing:
    fra: "Resource addressing"
    rfn_afn: "Feature addressing"
    
  layer_2_topology:
    fan: "Feature network graph"
    
  layer_3_extension:
    hookpoints: "Extension points"
    hook_abi: "Extension interface"
    
  layer_4_protocol:
    fhp: "Hook discovery & binding protocol"
    
  layer_5_marketplace:
    fmp: "Distribution & commerce protocol"
    
  layer_6_runtime:
    caem: "Execution runtime map"
```

---

## Integration Example

```yaml
complete_workflow:
  
  step_1_publish:
    vendor: "Publishes vector.search.engine via FMP"
    
  step_2_install:
    operator: "Installs package via FMP"
    
  step_3_register:
    fhp: "Publishes features & hooks"
    
  step_4_graph_update:
    fan: "Adds nodes & edges to graph"
    
  step_5_discovery:
    aia: "Discovers feature via FAN query"
    
  step_6_bind:
    fhp: "Binds hooks to hookpoints"
    
  step_7_execute:
    hrhe: "Executes feature with hook chain"
```

---

## Architectural Evolution

```yaml
evolution:
  os_era:
    abstraction: "syscall"
    
  web_era:
    abstraction: "API"
    
  cloud_era:
    abstraction: "service mesh"
    
  cosda_era:
    abstraction: "feature mesh"
    protocol: "FHP + FMP"
```

---

*Hook Ecosystem Protocols - Complete Reference*

*CSA - 2026-03-09*
*"From Extension Interface to Feature Marketplace"*
