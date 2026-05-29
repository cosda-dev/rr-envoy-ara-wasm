# HRH: Hook Registry Hub - Central Hook Storage & Policy

```yaml
header:
  id: AIL://hace.infra.core.hrh.architecture.v1
  intent: DECLARE_SCHEMA
  status: CANONICAL
  locale: vi-85
  version: "1.0.0"
  date: 2026-03-09
  
metadata:
  purpose: "Central registry for all hooks, hookpoints, and policies"
  location: "T:/hace/.hace/engine/infra/core/hrh/"
  analogy: "NPM registry for hooks, DNS for hook resolution"
```

---

## 🎯 Core Responsibilities

**HRH is the single source of truth for**:
1. Hook storage & metadata
2. Hookpoint contract registry
3. Priority resolution
4. FAN integration
5. Capability policy storage
6. Query & discovery API

---

## Part 1: Storage Architecture

### 1.1 Directory Structure

```yaml
hrh_structure:
  location: "T:/hace/.hace/engine/infra/core/hrh/"
  
  subdirectories:
    registry/:
      hooks/:
        core/: "Core hooks (T5)"
        system/: "System hooks (T4)"
        vendor/: "Vendor hooks (T2)"
        aia/: "AIA-generated hooks (T1)"
        
      hookpoints/:
        contracts/: "Hookpoint contracts"
        metadata/: "Hookpoint metadata"
        
    index/:
      by_target.db: "Index by RFN/AFN target"
      by_stage.db: "Index by stage (before/after/around/error)"
      by_priority.db: "Index by priority order"
      by_capability.db: "Index by required capabilities"
      
    policy/:
      capabilities/: "Capability policies per scope"
      contracts/: "RCM contract schemas"
      
    cache/:
      resolved_chains/: "Pre-resolved hook chains"
      compiled_plans/: "Compiled execution plans"
```

---

## Part 2: Hook Storage Schema

### 2.1 Hook Record Format

```yaml
# registry/hooks/vendor/cache_vector_query.yaml
hook_record:
  id: "vendor.cache.vector_query"
  version: "1.2.0"
  
  metadata:
    publisher: "vendor.cachetech"
    published_at: "2026-02-15T10:00:00Z"
    updated_at: "2026-03-01T14:30:00Z"
    signature: "Ed25519:abc123..."
    
  binding:
    target: "afn:vector.search.query.exec"
    stage: "before"
    priority: 50
    
  contract:
    input_schema: "vector_query_v1"
    output_schema: "vector_query_v1"
    schema_hash: "SHA256:def456..."
    
  capabilities:
    required: ["data.read", "storage.cache.write"]
    justification:
      data.read: "Read query vectors"
      storage.cache.write: "Cache results"
      
  runtime:
    isolation: "wasm"
    timeout_ms: 50
    memory_mb: 128
    
  artifact:
    wasm_module: "ho://r/hooks/vendor.cache.vector_query.v1.2.0.wasm"
    wasm_hash: "SHA256:ghi789..."
    
  status: "active"  # active | deprecated | suspended
```

---

## Part 3: Hookpoint Contract Registry

### 3.1 Hookpoint Contract Format

```yaml
# registry/hookpoints/contracts/royda.scheduler.before_enqueue.yaml
hookpoint_contract:
  id: "royda.scheduler.before_enqueue"
  version: "1.0.0"
  
  target:
    rfn: "royda.scheduler.enqueue.exec"
    
  stage: "before"
  
  contract:
    input_schema:
      type: "TaskRequest"
      fields:
        - name: "priority"
          type: "u8"
          range: [0, 255]
        - name: "task"
          type: "Task"
        - name: "actor"
          type: "ActorId"
          
    output_schema:
      type: "TaskRequest"
      description: "Modified or original task"
      
  capabilities:
    can_modify_input: true
    can_cancel_execution: true
    can_run_async: true
    
  authority:
    min_level: "T2+"
    
  metadata:
    description: "Called before task is added to queue"
    use_cases:
      - "Priority boosting for premium users"
      - "Task validation"
      - "Fraud detection"
```

---

## Part 4: Index Structures

### 4.1 By-Target Index (B-Tree)

```rust
// index/by_target.db
// Key: RFN/AFN target
// Value: Vec<HookId>

struct ByTargetIndex {
    tree: BTreeMap<String, Vec<HookId>>,
}

impl ByTargetIndex {
    pub fn lookup(&self, target: &str) -> Vec<HookId> {
        self.tree.get(target)
            .cloned()
            .unwrap_or_default()
    }
    
    pub fn insert(&mut self, target: String, hook_id: HookId) {
        self.tree.entry(target)
            .or_insert_with(Vec::new)
            .push(hook_id);
    }
}

// Example data:
// "afn:vector.search.query.exec" → [
//     "core.audit.log",
//     "vendor.cache.vector_query",
//     "aia.personalize.query"
// ]
```

### 4.2 By-Stage Index

```rust
// index/by_stage.db
struct ByStageIndex {
    before: HashMap<String, Vec<HookId>>,
    after: HashMap<String, Vec<HookId>>,
    around: HashMap<String, Vec<HookId>>,
    error: HashMap<String, Vec<HookId>>,
}

impl ByStageIndex {
    pub fn lookup(&self, target: &str, stage: Stage) -> Vec<HookId> {
        let map = match stage {
            Stage::Before => &self.before,
            Stage::After => &self.after,
            Stage::Around => &self.around,
            Stage::Error => &self.error,
        };
        
        map.get(target).cloned().unwrap_or_default()
    }
}
```

### 4.3 By-Priority Index (Sorted)

```rust
// index/by_priority.db
struct ByPriorityIndex {
    entries: BTreeMap<(i32, String), HookId>,
}

impl ByPriorityIndex {
    pub fn get_sorted(&self, target: &str) -> Vec<HookId> {
        self.entries.iter()
            .filter(|((_, t), _)| t == target)
            .map(|(_, hook_id)| hook_id.clone())
            .collect()
    }
    
    pub fn insert(&mut self, priority: i32, target: String, hook_id: HookId) {
        self.entries.insert((priority, target), hook_id);
    }
}

// Automatically sorted by (priority, target) key
// Returns hooks in ascending priority order
```

---

## Part 5: Query API

### 5.1 HRH Query Interface

```rust
// hrh/core/query.rs
pub trait HookRegistry {
    // Resolve hook chain for target
    fn resolve_hooks(
        &self, 
        target: &str, 
        stage: Stage,
    ) -> Vec<Hook>;
    
    // Get hookpoint contract
    fn get_hookpoint_contract(
        &self,
        hookpoint_id: &str,
    ) -> Option<HookpointContract>;
    
    // Lookup hook by ID
    fn get_hook(
        &self,
        hook_id: &str,
    ) -> Option<Hook>;
    
    // Search hooks by capability
    fn search_by_capability(
        &self,
        capability: &str,
    ) -> Vec<Hook>;
    
    // Validate hook against hookpoint
    fn validate_hook_binding(
        &self,
        hook: &Hook,
        hookpoint: &HookpointContract,
    ) -> Result<(), ValidationError>;
}
```

### 5.2 Query Examples

```rust
// Example 1: Resolve hook chain
let hooks = registry.resolve_hooks(
    "afn:vector.search.query.exec",
    Stage::Before,
);
// Returns:
// [
//   Hook { id: "core.audit.log", priority: -100 },
//   Hook { id: "vendor.cache.check", priority: 50 },
//   Hook { id: "aia.personalize", priority: 100 },
// ]

// Example 2: Get hookpoint
let contract = registry.get_hookpoint_contract(
    "royda.scheduler.before_enqueue"
)?;
// Returns full contract with schemas, capabilities

// Example 3: Search by capability
let hooks_with_cache = registry.search_by_capability(
    "storage.cache.write"
);
```

---

## Part 6: Policy Enforcement

### 6.1 Capability Policy Storage

```yaml
# policy/capabilities/vendor.yaml
vendor_policy:
  scope: "vendor"
  
  allowed_capabilities:
    - "data.read"
    - "data.write"
    - "storage.cache.read"
    - "storage.cache.write"
    - "infra.log"
    - "infra.metric"
    - "atom.invoke"
    
  denied_capabilities:
    - "write_config"     # Never allow config modification
    - "register_hook"    # Never allow dynamic hook registration
    - "feature.install"  # Never allow feature installation
    
  max_priority: 100
  min_priority: 1
```

### 6.2 Contract Schema Storage

```yaml
# policy/contracts/task_request_v1.yaml
contract_schema:
  schema_id: "TaskRequest_v1"
  version: "1.0.0"
  
  fields:
    priority:
      type: "u8"
      range: [0, 255]
      required: true
      
    task:
      type: "Task"
      required: true
      
    actor:
      type: "ActorId"
      required: true
      
    metadata:
      type: "Map<String, Value>"
      required: false
```

---

## Part 7: Registration Flow

### 7.1 Hook Registration Process

```rust
// hrh/core/register.rs
pub struct HookRegistrar {
    registry: HookRegistry,
    validator: Validator,
    indexer: Indexer,
}

impl HookRegistrar {
    pub async fn register_hook(
        &mut self,
        hook: HookDescriptor,
    ) -> Result<HookId> {
        // Step 1: Validate hook descriptor
        self.validator.validate_hook(&hook)?;
        
        // Step 2: Check hookpoint exists
        let hookpoint = self.registry.get_hookpoint_contract(
            &hook.target
        ).ok_or(Error::HookpointNotFound)?;
        
        // Step 3: Validate hook against contract
        self.validator.validate_against_contract(
            &hook,
            &hookpoint,
        )?;
        
        // Step 4: Check capability policy
        self.validator.validate_capabilities(
            &hook.capabilities,
            &hook.scope,
        )?;
        
        // Step 5: Verify signature
        self.validator.verify_signature(&hook)?;
        
        // Step 6: Store hook
        let hook_id = self.registry.store_hook(hook.clone())?;
        
        // Step 7: Update indices
        self.indexer.index_hook(&hook_id, &hook).await?;
        
        // Step 8: Invalidate cache
        self.invalidate_cache_for_target(&hook.target).await?;
        
        Ok(hook_id)
    }
}
```

---

## Part 8: Cache Layer

### 8.1 Resolved Chain Cache

```rust
// cache/resolved_chains/
// Key: (target, stage)
// Value: Vec<Hook> (pre-resolved, sorted)

struct ResolvedChainCache {
    cache: HashMap<(String, Stage), Arc<Vec<Hook>>>,
    ttl: Duration,
}

impl ResolvedChainCache {
    pub async fn get_or_resolve(
        &mut self,
        target: &str,
        stage: Stage,
        registry: &HookRegistry,
    ) -> Arc<Vec<Hook>> {
        let key = (target.to_string(), stage);
        
        if let Some(cached) = self.cache.get(&key) {
            return cached.clone();
        }
        
        // Resolve from registry
        let hooks = registry.resolve_hooks(target, stage);
        let arc_hooks = Arc::new(hooks);
        
        self.cache.insert(key, arc_hooks.clone());
        
        arc_hooks
    }
    
    pub fn invalidate(&mut self, target: &str) {
        self.cache.retain(|(t, _), _| t != target);
    }
}
```

---

## Part 9: FAN Integration

### 9.1 Hook → FAN Node Sync

```rust
// hrh/integration/fan_sync.rs
pub struct FanSynchronizer {
    fan_client: FanClient,
}

impl FanSynchronizer {
    pub async fn sync_hook_to_fan(
        &self,
        hook: &Hook,
    ) -> Result<()> {
        // Create FAN node for hook
        let fan_node = FanNode {
            id: format!("hook:{}", hook.id),
            type: NodeType::Hook,
            metadata: hook.metadata.clone(),
        };
        
        self.fan_client.add_node(fan_node).await?;
        
        // Create edge: hook → feature
        let edge = FanEdge {
            from: format!("hook:{}", hook.id),
            to: hook.target.clone(),
            edge_type: EdgeType::Hook,
        };
        
        self.fan_client.add_edge(edge).await?;
        
        Ok(())
    }
}
```

---

## Part 10: Storage Implementation

### 10.1 File-Based Storage (Production)

```rust
// hrh/storage/file_storage.rs
pub struct FileBasedStorage {
    base_path: PathBuf,
}

impl HookStorage for FileBasedStorage {
    fn store_hook(&self, hook: Hook) -> Result<HookId> {
        let scope_dir = self.base_path
            .join("registry/hooks")
            .join(&hook.scope);
            
        std::fs::create_dir_all(&scope_dir)?;
        
        let file_path = scope_dir.join(format!(
            "{}.yaml",
            hook.id
        ));
        
        let yaml = serde_yaml::to_string(&hook)?;
        std::fs::write(file_path, yaml)?;
        
        Ok(HookId::from(hook.id))
    }
    
    fn load_hook(&self, hook_id: &HookId) -> Result<Hook> {
        // Search across all scopes
        for scope in ["core", "system", "vendor", "aia"] {
            let file_path = self.base_path
                .join("registry/hooks")
                .join(scope)
                .join(format!("{}.yaml", hook_id));
                
            if file_path.exists() {
                let yaml = std::fs::read_to_string(file_path)?;
                let hook: Hook = serde_yaml::from_str(&yaml)?;
                return Ok(hook);
            }
        }
        
        Err(Error::HookNotFound)
    }
}
```

---

*Token limit reached - HRH Part 1/2 complete*

*Next: Query optimization, distributed registry, replication*

*CSA - 2026-03-09*
