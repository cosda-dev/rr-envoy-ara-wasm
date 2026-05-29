# HCM: Hook Capability Model - OS-Kernel Style Security

```yaml
header:
  id: AIL://hace.infra.hooks.hcm-v1.spec
  intent: DECLARE_SCHEMA
  status: CANONICAL
  locale: vi-85
  version: "1.0.0"
  date: 2026-03-09
  
metadata:
  purpose: "Capability-based security model cho Cosda hook system"
  analogy: "OS kernel capability security + microkernel sandbox"
  authority: "Prevents hooks from accessing resources beyond permissions"
```

---

## 🎯 Core Philosophy

**HCM biến hooks từ unrestricted callbacks thành capability-bounded functions**

```yaml
security_model:
  traditional: "hook() → callback (unlimited access)"
  hcm: "hook() → capability-checked → sandbox-exec → limited access"
  
principle:
  hook: "Hook = Function + Capability Set + Sandbox"
```

---

## 1. Capability Categories (20 Types)

### 1.1 Core Capabilities

**System-level operations**:

```yaml
core_capabilities:
  read_config:
    description: "Read system configuration"
    risk_level: "LOW"
    required_authority: "T2+"
    
  write_config:
    description: "Write system configuration"
    risk_level: "HIGH"
    required_authority: "T4+"
    
  emit_event:
    description: "Emit events into CAEM"
    risk_level: "MEDIUM"
    required_authority: "T2+"
    
  read_state:
    description: "Read runtime state"
    risk_level: "LOW"
    required_authority: "T2+"
    
  write_state:
    description: "Mutate runtime state"
    risk_level: "HIGH"
    required_authority: "T3+"
    
  register_hook:
    description: "Register new hooks dynamically"
    risk_level: "CRITICAL"
    required_authority: "T4+"
```

---

### 1.2 Data Capabilities

**Data access operations**:

```yaml
data_capabilities:
  data.read:
    description: "Read dataset/datastore"
    risk_level: "LOW"
    required_authority: "T1+"
    scope: ["local", "remote", "cache"]
    
  data.write:
    description: "Write to dataset/datastore"
    risk_level: "MEDIUM"
    required_authority: "T2+"
    scope: ["local", "cache"]
    
  data.stream:
    description: "Subscribe to data streams"
    risk_level: "MEDIUM"
    required_authority: "T2+"
    bandwidth_limit: "10MB/s"
    
  data.delete:
    description: "Delete data"
    risk_level: "HIGH"
    required_authority: "T3+"
    
  data.export:
    description: "Export data outside system"
    risk_level: "CRITICAL"
    required_authority: "T4+"
```

---

### 1.3 Execution Capabilities

**Execute other compute units**:

```yaml
execution_capabilities:
  atom.invoke:
    description: "Invoke Atom (nano compute unit)"
    risk_level: "MEDIUM"
    required_authority: "T2+"
    resource_limit:
      cpu_ms: 100
      memory_mb: 64
      
  engine.invoke:
    description: "Invoke Engine (macro compute)"
    risk_level: "HIGH"
    required_authority: "T3+"
    resource_limit:
      cpu_ms: 1000
      memory_mb: 512
      
  ape.spawn:
    description: "Spawn APE instance"
    risk_level: "HIGH"
    required_authority: "T3+"
    
  hook.chain:
    description: "Chain to other hooks"
    risk_level: "MEDIUM"
    required_authority: "T2+"
```

---

### 1.4 Marketplace Capabilities

**FMP operations**:

```yaml
marketplace_capabilities:
  feature.install:
    description: "Install features from marketplace"
    risk_level: "HIGH"
    required_authority: "T3+"
    
  feature.update:
    description: "Update installed features"
    risk_level: "MEDIUM"
    required_authority: "T2+"
    
  feature.publish:
    description: "Publish features to marketplace"
    risk_level: "HIGH"
    required_authority: "T3+"
    signature_required: true
    
  feature.discover:
    description: "Query marketplace"
    risk_level: "LOW"
    required_authority: "T1+"
```

---

### 1.5 Infrastructure Capabilities

**Infra services**:

```yaml
infra_capabilities:
  infra.log:
    description: "Write to system logs"
    risk_level: "LOW"
    required_authority: "T1+"
    rate_limit: "1000/min"
    
  infra.metric:
    description: "Emit metrics"
    risk_level: "LOW"
    required_authority: "T1+"
    
  infra.trace:
    description: "Write execution traces to CAEM"
    risk_level: "MEDIUM"
    required_authority: "T2+"
    
  infra.alert:
    description: "Send system alerts"
    risk_level: "MEDIUM"
    required_authority: "T2+"
```

---

### 1.6 Network Capabilities

```yaml
network_capabilities:
  net.http:
    description: "Make HTTP requests"
    risk_level: "MEDIUM"
    required_authority: "T2+"
    allowed_domains: "whitelist only"
    
  net.socket:
    description: "Open raw sockets"
    risk_level: "HIGH"
    required_authority: "T4+"
    
  net.grpc:
    description: "gRPC calls"
    risk_level: "MEDIUM"
    required_authority: "T2+"
```

---

### 1.7 Storage Capabilities

```yaml
storage_capabilities:
  storage.cache.read:
    description: "Read from cache"
    risk_level: "LOW"
    required_authority: "T1+"
    
  storage.cache.write:
    description: "Write to cache"
    risk_level: "MEDIUM"
    required_authority: "T2+"
    size_limit: "10MB"
    ttl_max: "3600s"
    
  storage.object.get:
    description: "Get object from storage"
    risk_level: "LOW"
    required_authority: "T2+"
    
  storage.object.put:
    description: "Put object to storage"
    risk_level: "MEDIUM"
    required_authority: "T2+"
```

---

## 2. Hook Capability Descriptor

**Every hook MUST declare capabilities**:

```yaml
hook_descriptor:
  hook_id: "vendor.cache.vector_query"
  version: "1.0.0"
  
  capabilities:
    - "data.read"
    - "storage.cache.read"
    - "storage.cache.write"
    - "infra.metric"
    
  justification:
    data.read: "Read query vectors from input"
    storage.cache.read: "Check if result cached"
    storage.cache.write: "Cache result for future queries"
    infra.metric: "Emit cache hit/miss metrics"
```

---

## 3. Capability Token (Signed)

**Runtime validation via cryptographic tokens**:

```yaml
capability_token:
  format: "JWT-style signed token"
  
  payload:
    hook_id: "vendor.cache.vector_query"
    capabilities: ["data.read", "storage.cache.write"]
    actor: "user_12345"
    authority_level: "T2"
    issued_at: "2026-03-09T10:00:00Z"
    expires_at: "2026-03-09T11:00:00Z"
    
  signature:
    algorithm: "Ed25519"
    key: "hrh_signing_key"
    
verification_flow:
  step_1: "Hook presents token"
  step_2: "HRHE verifies signature"
  step_3: "Check expiry"
  step_4: "Validate capabilities match declared"
  step_5: "Execute or reject"
```

---

## 4. Sandbox Configuration

**Hooks run in isolated sandbox**:

```yaml
sandbox_spec:
  hook_id: "vendor.cache.vector_query"
  
  isolation:
    mode: "wasm"  # wasm | container | native
    
  resource_limits:
    memory_mb: 128
    cpu_ms: 50
    timeout_ms: 100
    
  capability_scope:
    - "data.read"
    - "storage.cache.write"
    
  network_policy:
    allow: []  # No network access
    
  filesystem_policy:
    allow_read: ["/tmp/cache"]
    allow_write: ["/tmp/cache"]
```

---

## 5. Capability Escalation Protocol

**Request additional capabilities at runtime**:

```yaml
escalation_request:
  hook_id: "vendor.recommendation.rank"
  current_capabilities: ["data.read"]
  
  request:
    capability: "engine.invoke"
    reason: "Need to invoke ranking engine"
    duration: "1h"
    
verification_via_rcm:
  step_1: "Submit escalation request"
  step_2: "RCM (Rule Contract Model) validates"
  step_3: "Check if contract allows engine.invoke"
  step_4: "ARA authority check"
  step_5: "Grant temporary token or reject"
  
temporary_token:
  capabilities: ["data.read", "engine.invoke"]
  expires_at: "2026-03-09T12:00:00Z"
```

---

## 6. Capability Enforcement Layer

**Where enforcement happens**:

```yaml
enforcement_points:
  
  location: "infra/core/hrh/"
  
  pipeline:
    hook_call:
      action: "Hook invoked"
      
    capability_check:
      action: "Validate token signature"
      validator: "hrh/security/capability_validator.rs"
      
    contract_verify:
      action: "Check RCM contract"
      validator: "hrh/security/contract_checker.rs"
      
    sandbox_init:
      action: "Initialize WASM sandbox"
      runtime: "wasmtime with wasi-nn"
      
    sandbox_exec:
      action: "Execute hook in sandbox"
      monitor: "Resource usage tracking"
      
    result_commit:
      action: "Collect metrics, commit changes"
```

---

## 7. CAEM Integration

**Capabilities in execution map**:

```yaml
caem_node:
  type: "hook"
  id: "vendor.cache.vector_query"
  
  capabilities:
    declared: ["data.read", "storage.cache.write"]
    granted: ["data.read", "storage.cache.write"]
    
  sandbox:
    memory_mb: 128
    cpu_ms: 50
    
  routing_rule:
    "Only route execution if capabilities match actor"
```

---

## 8. ARA Integration

**Authority Right Action checks**:

```yaml
ara_capability_check:
  
  hook_capability: ["data.read", "storage.cache.write"]
  actor_capability: ["data.read", "storage.cache.write", "admin"]
  
  rule: "hook_cap ⊆ actor_cap"
  
  check:
    data.read: "✅ actor has data.read"
    storage.cache.write: "✅ actor has storage.cache.write"
    
  result: "ALLOW (subset match)"
```

**Failure case**:

```yaml
hook_capability: ["engine.invoke"]
actor_capability: ["data.read"]

result: "DENY - engine.invoke not in actor capability"
action: "Skip hook + log security violation"
```

---

## 9. Capability Inheritance

**Module-level inheritance**:

```yaml
module_capabilities:
  module_id: "mod.analytics"
  
  capabilities:
    - "data.read"
    - "infra.metric"
    - "infra.log"
    
hooks_inherit:
  - id: "mod.analytics.collect"
    inherit: "mod.analytics"
    additional: ["storage.cache.write"]
    
  - id: "mod.analytics.report"
    inherit: "mod.analytics"
    additional: ["data.export"]  # Requires T4+
```

---

## 10. Capability Namespace

**Prevent conflicts**:

```yaml
namespace_structure:
  format: "<domain>.<category>.<action>"
  
  domains:
    core: "Core system capabilities"
    infra: "Infrastructure services"
    data: "Data operations"
    atom: "Atom execution"
    engine: "Engine execution"
    feature: "Feature marketplace"
    vendor: "Vendor-specific"
    
  examples:
    - "core.write_config"
    - "infra.metric"
    - "data.read"
    - "atom.invoke"
    - "vendor.stripe.charge"
```

---

## 11. Marketplace Capability Control

**FMP enforces vendor limits**:

```yaml
vendor_hook_policy:
  vendor_id: "vendor.ai.recommendation"
  
  allowed_capabilities:
    - "data.read"
    - "atom.invoke"
    - "infra.metric"
    
  denied_capabilities:
    - "write_config"  # Never allow vendors to modify config
    - "feature.install"  # Never allow vendors to install features
    - "register_hook"  # Never allow vendors to register hooks
    
  enforcement:
    "FMP rejects hooks with denied capabilities at publish time"
```

---

## 12. Capability Versioning

```yaml
capability_versioning:
  
  atom.invoke@1:
    description: "Original atom invocation"
    deprecated: false
    
  atom.invoke@2:
    description: "Atom invocation with resource hints"
    added_fields: ["resource_hint"]
    backward_compatible: true
    
  migration:
    atom.invoke@1: "Automatically upgraded to @2"
```

---

## 13. Audit Logging

**All capability usage logged**:

```yaml
audit_log_entry:
  timestamp: "2026-03-09T10:30:15Z"
  hook_id: "vendor.cache.vector_query"
  actor: "user_12345"
  
  capability_used: "storage.cache.write"
  
  context:
    feature: "afn:vector.search.query.exec"
    trace_id: "0xA93F2"
    
  result: "SUCCESS"
  
  resource_usage:
    memory_mb: 45
    cpu_ms: 12
    
storage:
  location: "infra/logs/capability-audit/"
  retention: "90 days"
  
use_cases:
  - "Security incident investigation"
  - "Vendor billing (usage-based pricing)"
  - "Compliance audits"
```

---

## 14. Capability Failure Modes

**When capability check fails**:

```yaml
failure_scenarios:
  
  missing_capability:
    hook_requests: "engine.invoke"
    actor_has: ["data.read"]
    result: "HOOK_CAPABILITY_DENIED"
    action: "Skip hook, log violation, continue execution"
    
  expired_token:
    result: "HOOK_TOKEN_EXPIRED"
    action: "Reject execution, alert HI"
    
  invalid_signature:
    result: "HOOK_TOKEN_INVALID"
    action: "Reject execution, security alert"
    
caem_fallback:
  strategy: "Skip denied hook, continue with next hook in chain"
  
  example:
    original_chain:
      - "hook.cache.check"  # ✅ ALLOW
      - "hook.rank.optimize"  # ❌ DENY
      - "hook.metric.emit"  # ✅ ALLOW
      
    executed_chain:
      - "hook.cache.check"
      - "hook.metric.emit"  # rank.optimize skipped
```

---

## 15. Capability Graph Visualization

```yaml
capability_graph:
  
  hook: "vendor.recommendation.rank"
  
  capabilities:
    - data.read → atom.fetch
    - atom.invoke → atom.rank_engine
    - infra.metric → metric_service
    
  visualization:
    "hook.rank
       ├─ data.read → Dataset
       ├─ atom.invoke → RankEngine
       └─ infra.metric → MetricCollector"
```

---

## 16. Capability DSL

**Declarative capability grammar**:

```rust
// Rust-style DSL
hook! {
    id: "vendor.cache.vector_query",
    
    capabilities {
        data.read,
        storage.cache.read,
        storage.cache.write,
        infra.metric,
    },
    
    sandbox {
        memory: 128.mb(),
        cpu: 50.ms(),
        isolation: Wasm,
    },
    
    handle(query, ctx) {
        // Hook logic
    }
}
```

---

## 17. Hook ABI Integration

**Capability in ABI contract**:

```yaml
hook_abi:
  input_schema: "vector_query_v1"
  output_schema: "vector_result_v1"
  
  capability_set:
    - "data.read"
    - "storage.cache.write"
    
  verification:
    "ABI checks capability before binding hook to feature"
```

---

## 18. Runtime Enforcement Architecture

```yaml
hcm_runtime_stack:
  
  layer_1_registration:
    location: "infra/core/hrh/registry/"
    action: "Store hook capabilities"
    
  layer_2_token_service:
    location: "infra/security/hcm/token/"
    action: "Issue & verify capability tokens"
    
  layer_3_sandbox:
    location: "infra/hooks/runtime/sandbox/"
    action: "WASM runtime with capability bounds"
    
  layer_4_monitor:
    location: "infra/security/hcm/monitor/"
    action: "Resource usage tracking"
    
  layer_5_audit:
    location: "infra/logs/capability-audit/"
    action: "Audit log storage"
```

---

## 19. Integration with Complete Stack

```yaml
hcm_integrations:
  
  chg_v1:
    purpose: "Capabilities declared in hook grammar"
    
  ara:
    purpose: "Authority checks capability subset"
    
  rcm:
    purpose: "Contract validates capability requirements"
    
  fan:
    purpose: "Graph nodes tagged with capabilities"
    
  caem:
    purpose: "Execution map enforces capability routing"
    
  hrh:
    purpose: "Registry stores capability metadata"
    
  hrhe:
    purpose: "Runtime enforces capability checks"
    
  fmp:
    purpose: "Marketplace validates vendor capabilities"
```

---

## 20. Complete Example

```yaml
# Complete hook with HCM
hook:
  id: "vendor.recommendation.personalize"
  version: "1.2.0"
  
  target:
    afn: "vector.search.query.exec"
    stage: "before"
    
  # HCM - Capability declaration
  capabilities:
    - "data.read"      # Read user profile
    - "atom.invoke"    # Invoke personalization atom
    - "infra.metric"   # Emit metrics
    
  justification:
    data.read: "Access user preference data"
    atom.invoke: "Run personalization algorithm"
    infra.metric: "Track personalization effectiveness"
    
  # Sandbox config
  sandbox:
    isolation: "wasm"
    memory_mb: 256
    cpu_ms: 100
    timeout_ms: 200
    
  # Runtime token (issued by HRH)
  token:
    signature: "Ed25519:abc123..."
    issued: "2026-03-09T10:00:00Z"
    expires: "2026-03-09T11:00:00Z"
```

**Execution flow**:
```
1. Hook invoked
2. HRHE validates token signature ✅
3. Check capabilities ⊆ actor capabilities ✅
4. Initialize WASM sandbox with limits
5. Execute hook
6. Monitor resource usage
7. Audit log capability usage
8. Return result
```

---

*HCM v1 Complete - 20 Capability Categories*

*CSA - 2026-03-09*

*"OS-Kernel Security for Hook Execution"*
