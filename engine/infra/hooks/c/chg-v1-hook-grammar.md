# CHG-v1: Cosda Hook Grammar Specification

```yaml
header:
  id: AIL://hace.infra.hooks.chg-v1.spec
  intent: DECLARE_SCHEMA
  status: CANONICAL
  locale: vi-85
  version: "1.0.0"
  date: 2026-03-09
  
metadata:
  purpose: "Runtime-grade hook grammar cho Cosda execution graph"
  refinement: "Drupal concept + Laravel DSL + Runtime capability"
  authority: "Replaces simple callback hooks with execution nodes"
```

---

## 🎯 Core Philosophy

**CHG-v1 biến hooks từ callback functions thành execution graph nodes**

```yaml
evolution:
  drupal_v1: "hook = callback function"
  chg_v1: "hook = policy-aware execution interceptor"
  
integration:
  ara: "Authority enforcement"
  rcm: "Contract typing"
  fan: "Execution graph"
  caem: "Runtime map"
```

---

## Rule 1: Hook Address Standard

**Format**:
```
hook:<engine>.<module>.<feature>@<stage>
```

**Examples**:
```yaml
valid_hooks:
  - "hook:vector.search.query@before"
  - "hook:agent.chat.reply@after"
  - "hook:royda.scheduler.dispatch@around"
  - "hook:payment.stripe.charge@error"
```

**Rationale**: Namespace prevents conflicts, enables graph routing

---

## Rule 2: Feature Binding

**Every hook MUST bind to RFN/AFN**:
```yaml
hook_binding:
  hook_id: "hook:vector.search.query@before"
  target: "afn:vector.search.query.exec"
```

**Enforcement**: Hook Registry validates binding at registration

---

## Rule 3: Stage Classification

**4 canonical stages**:

```yaml
stages:
  before:
    timing: "Pre-execution"
    can_modify: true
    can_cancel: true
    use_case: "Input validation, caching, pre-processing"
    
  around:
    timing: "Wrap execution"
    can_modify: true
    can_cancel: true
    use_case: "Transaction, retry logic, monitoring"
    
  after:
    timing: "Post-execution"
    can_modify: true
    can_cancel: false
    use_case: "Logging, metrics, notifications"
    
  error:
    timing: "On exception"
    can_modify: false
    can_cancel: false
    use_case: "Error recovery, fallback, alerting"
```

---

## Rule 4: Namespace Hierarchy

```yaml
namespace_structure:
  format: "<scope>.<engine>.<module>.<name>"
  
  scopes:
    core:
      authority: "T5 (Royda kernel)"
      priority_range: [-100, -50]
      
    system:
      authority: "T4 (BigTech partners)"
      priority_range: [-49, 0]
      
    vendor:
      authority: "T2 (Marketplace vendors)"
      priority_range: [1, 100]
      
    aia:
      authority: "T1 (AIA Cogen)"
      priority_range: [101, 200]
      
    site:
      authority: "T0 (Site-specific)"
      priority_range: [201, 300]
```

**Example**:
```
vendor.cache.vector_query
```

---

## Rule 5: Hook Declaration Manifest

**Canonical structure**:
```yaml
hook:
  id: "vendor.cache.vector_query"
  version: "1.0.0"
  
  target:
    afn: "vector.search.query.exec"
    stage: "before"
    
  priority: 50
  
  contract:
    input_schema: "vector_query_v1"
    output_schema: "vector_query_v1"
    
  authority:
    capability: ["data.read", "cache.write"]
    gate: "rfn:mother.auth.verify.exec"
    
  runtime:
    isolation: "wasm"
    timeout_ms: 50
    memory_mb: 128
```

---

## Rule 6: Execution Context (Immutable)

**Hook receives context object**:
```yaml
hook_context:
  feature:
    address: "afn:vector.search.query.exec"
    version: "v1.2.0"
    
  actor:
    type: "user"
    id: "user_12345"
    authority_level: "T2"
    
  trace:
    id: "0xA93F2B1C"
    parent_span: "0x92AF"
    
  runtime:
    site: "production"
    region: "us-east-1"
    
  request:
    timestamp: "2026-03-09T10:30:00Z"
    headers: {...}
```

**Immutability**: Context CANNOT be modified by hooks

---

## Rule 7: Conditional Execution

**DSL**:
```php
Hook::on('afn:vector.search.query.exec')
    ->stage('before')
    ->when(['topk' => '>10', 'user.premium' => true])
    ->priority(50)
    ->handle($query);
```

**YAML equivalent**:
```yaml
conditions:
  - field: "request.topk"
    operator: ">"
    value: 10
  - field: "context.actor.premium"
    operator: "=="
    value: true
```

---

## Rule 8: Parameter Injection

**DSL**:
```php
->with(['cache_ttl' => 3600, 'strategy' => 'lru'])
```

**Purpose**: Hook configuration without hardcoding

---

## Rule 9: Priority-Based Ordering

**Execution order**: `stage → priority (ASC) → hook_id (lexicographic)`

**Example chain**:
```yaml
before_hooks:
  - {priority: -100, id: "core.audit.log"}
  - {priority: 0, id: "system.auth.verify"}
  - {priority: 50, id: "vendor.cache.check"}
  - {priority: 100, id: "aia.personalize.query"}
```

---

## Rule 10: Isolation Modes

```yaml
isolation:
  wasm:
    recommended: true
    portability: "high"
    overhead: "low"
    
  container:
    recommended: false
    portability: "medium"
    overhead: "high"
    
  native:
    recommended: false
    security: "low"
    performance: "highest"
```

**Default**: WASM sandbox

---

## Rule 11: Deterministic Execution

**Guarantee**: Same input + same hooks → same output

**Requirements**:
- Priority-based ordering
- Stable sort by hook_id
- No external randomness
- No wall-clock dependencies (use trace timestamp)

---

## Rule 12: Contract Typing (RCM)

**Input/Output schemas MUST be declared**:
```yaml
contract:
  input_schema:
    type: "vector_query_v1"
    fields:
      - name: "query_vector"
        type: "float[]"
        dimension: 768
      - name: "topk"
        type: "uint32"
        
  output_schema:
    type: "vector_query_v1"  # Same or compatible
```

**Enforcement**: Runtime validates schema match

---

## Rule 13: Authority Enforcement (ARA)

**Every hook execution checks**:
```yaml
ara_check:
  hook_capability: ["data.read", "cache.write"]
  actor_capability: ["data.read", "cache.write", "admin"]
  
  rule: "hook_capability ⊆ actor_capability"
  
  result: "ALLOW (subset match)"
```

**Failure → Hook skipped + logged**

---

## Rule 14: Return Modes

```yaml
return_modes:
  pass:
    description: "Continue with original input"
    modifies: false
    
  modify:
    description: "Continue with modified input"
    modifies: true
    
  block:
    description: "Stop execution, return error"
    modifies: false
    
  emit:
    description: "Emit event, continue execution"
    modifies: false
```

**Example**:
```rust
fn hook_handler(query: Query) -> HookResult {
    if is_blocked(query) {
        return HookResult::Block(Error::Forbidden);
    }
    HookResult::Modify(optimized_query)
}
```

---

## Rule 15: FHP Discovery Protocol

**Hooks MUST register via FHP**:
```yaml
fhp_workflow:
  step_1:
    operation: "FHP.publish_hook"
    payload:
      hook_id: "vendor.cache.vector_query"
      target: "afn:vector.search.query.exec"
      
  step_2:
    operation: "HRH.register"
    storage: "infra/hooks/registry/"
    
  step_3:
    operation: "FAN.add_edge"
    edge: {from: "hook", to: "feature", type: "hook"}
```

---

## Rule 16: FAN Graph Integration

**Hooks become FAN nodes**:
```
vendor.cache.before_query  [HOOK NODE]
   ↓ [hook edge]
vector.search.query.exec  [FEATURE NODE]
   ↓ [call edge]
mother.llm.inference.exec  [RFN NODE]
```

**Query**: `FAN.path("hook:vendor.cache.vector_query@before", "rfn:mother.llm.inference.exec")`

---

## Rule 17: CAEM Assembly

**Hooks as pipeline components**:
```yaml
caem_execution_map:
  ape: "agent.chat.pipeline"
  
  nodes:
    - id: "hook.rag.assemble"
      type: "hook"
      stage: "before"
      
    - id: "atom.vector.query"
      type: "atom"
      
    - id: "hook.rank.optimize"
      type: "hook"
      stage: "after"
      
  links:
    - {from: "hook.rag.assemble", to: "atom.vector.query"}
    - {from: "atom.vector.query", to: "hook.rank.optimize"}
```

---

## Rule 18: Versioning

```yaml
hook_versioning:
  semantic: "major.minor.patch"
  
  compatibility_check:
    - "hook_abi_version"
    - "target_rfn_afn_version"
    - "contract_schema_version"
    
  example:
    hook_version: "1.2.0"
    compatible_with:
      - "hook_abi: 1.x"
      - "afn:vector.search.query.exec: v1.x"
```

---

## Complete DSL Example

```php
// CHG-v1 Grammar in Laravel-style
Hook::on('afn:vector.search.query.exec')
    ->stage('before')
    ->when([
        'topk' => '>10',
        'user.premium' => true,
    ])
    ->with([
        'cache_ttl' => 3600,
        'strategy' => 'lru',
    ])
    ->priority(50)
    ->contract('vector_query_v1', 'vector_query_v1')
    ->authority(['data.read', 'cache.write'])
    ->isolation('wasm')
    ->timeout(50) // ms
    ->handle(function($query, $context) {
        // Hook logic
        if (cache_exists($query->hash)) {
            return HookResult::Modify(cached_result);
        }
        return HookResult::Pass;
    });
```

---

## Runtime Execution Flow

```yaml
hook_execution:
  step_1_resolve:
    action: "HRHE resolves hook chain for feature"
    
  step_2_ara_check:
    action: "Validate hook capabilities"
    
  step_3_contract_check:
    action: "Validate input schema"
    
  step_4_sandbox_init:
    action: "Initialize WASM sandbox"
    
  step_5_execute:
    action: "Run hook chain (before → around → after)"
    
  step_6_feature_exec:
    action: "Execute target feature"
    
  step_7_cleanup:
    action: "Collect metrics, emit traces"
```

---

## Integration Points

```yaml
chg_integrations:
  fan:
    purpose: "Hooks as graph nodes"
    
  fhp:
    purpose: "Hook discovery & binding"
    
  fmp:
    purpose: "Marketplace distribution"
    
  ara:
    purpose: "Authority enforcement"
    
  rcm:
    purpose: "Contract typing"
    
  caem:
    purpose: "Execution map assembly"
    
  hrh:
    purpose: "Hook registry storage"
    
  hrhe:
    purpose: "Hook runtime execution"
```

---

*CHG-v1 Specification Complete*

*CSA - 2026-03-09*

*"From Callbacks to Execution Nodes"*
