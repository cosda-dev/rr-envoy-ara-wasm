# SRBE Orchestration - Alliance Intent Language v1.0
# Sand Resource Base Engine - Điều phối IPO

```yaml
ail_meta:
  version: "1.0.0"
  format: hybrid_md_yaml
  locale: vi-85-en-core
  domain: ros.resource-base.srb.orchestration
  era: "5"
  created: "2026-02-27"
  authority: CRD
  tags: [srbe, orchestration, ipo, hooks, coordinator]
```

---

# I. IPO Pattern (Input-Process-Output)

## 1.1 Nguyên tắc IPO

```yaml
ipo_principles:
  pattern: input → process → output
  
  input_stage:
    - validation
    - authorization
    - policy_check
    - resource_allocation
  
  process_stage:
    - core_logic_execution
    - state_mutation
    - provider_interaction
  
  output_stage:
    - integrity_verification
    - audit_logging
    - event_emission
    - cleanup
  
  error_handling:
    - explicit_errors
    - no_silent_failure
    - rollback_on_failure
```

---

## 1.2 IPO Flow Diagram

```
┌─────────────────────────────────────────┐
│          INPUT STAGE                     │
├─────────────────────────────────────────┤
│  1. Validate parameters                 │
│  2. Check policy constraints            │
│  3. Verify authorization                │
│  4. Allocate resources                  │
└──────────────┬──────────────────────────┘
               │
               ↓
┌─────────────────────────────────────────┐
│         PROCESS STAGE                    │
├─────────────────────────────────────────┤
│  1. Execute core logic                  │
│  2. Mutate state                        │
│  3. Interact with providers             │
│  4. Handle chunk operations             │
└──────────────┬──────────────────────────┘
               │
               ↓
┌─────────────────────────────────────────┐
│         OUTPUT STAGE                     │
├─────────────────────────────────────────┤
│  1. Verify integrity                    │
│  2. Emit events                         │
│  3. Log audit trail                     │
│  4. Cleanup buffers                     │
└──────────────┬──────────────────────────┘
               │
               ↓
           [Result]
```

---

# II. Core Operations (IPO Implementation)

## 2.1 store_resource

### IPO Spec

```yaml
operation: store_resource
  
input:
  parameters:
    data: "&[u8]"
    options: "StoreOptions"
  
  validation:
    - data_not_empty
    - size_within_policy
    - content_type_allowed
  
  authorization:
    - actor_identified
    - quota_available
  
  pre_conditions:
    - buffer_pool_available
    - provider_healthy

process:
  steps:
    1: hash_content
    2: build_qca
    3: route_to_provider
    4: write_chunks
    5: create_manifest
    6: persist_manifest
  
  state_mutations:
    - manifest_state: Draft → Pending → Final
    - provider_metadata: create
  
  provider_interaction:
    - select_by_policy
    - write_with_retry
    - verify_write

output:
  verification:
    - compute_hash_match
    - manifest_signature_valid
  
  events:
    - resource_stored(qca)
    - qca_generated(qca, hash)
  
  audit:
    - log_store_success
    - log_provider_used
  
  cleanup:
    - release_buffers
    - clear_temp_state
  
  return:
    type: "Result<Qca, SrbError>"
    success: Qca
    errors: [policy_violation, write_failed, verification_failed]
```

### Implementation

```rust
// src/orch.rs

impl<const N: usize> SrbEngine<N> {
    
    pub fn store_resource(
        &mut self, 
        data: &[u8],
        options: StoreOptions,
    ) -> Result<Qca, SrbError> {
        
        // ===== INPUT STAGE =====
        
        // 1. Validate data
        if data.is_empty() {
            return Err(SrbError::EmptyData);
        }
        
        // 2. Policy check
        self.policy.validate_write(data, &options)?;
        
        // 3. Authorization
        if let Some(ref actor) = options.actor {
            self.policy.check_quota(actor)?;
        }
        
        // 4. Allocate buffer
        let mut qca_buffer = [0u8; 80];
        
        // ===== PROCESS STAGE =====
        
        // 1. Hash content
        let hash = crypto::hash::hash_bytes(data);
        
        // 2. Build QCA
        let qca = QcaBuilder::new(options.provider_prefix)
            .storage_type(StorageType::Native)
            .timestamp(self.get_timestamp())
            .domain(options.domain)
            .content_hash(&hash)
            .build()?;
        
        // 3. Select provider
        let provider = self.select_provider(&options.provider_policy)?;
        
        // 4. Write to provider
        let qca_len = provider.write(data, &mut qca_buffer)?;
        
        // 5. Create manifest
        let manifest = self.create_manifest(&qca, data.len(), &hash)?;
        
        // 6. Persist manifest
        self.persist_manifest(&manifest)?;
        
        // ===== OUTPUT STAGE =====
        
        // 1. Verify write
        let verified = self.core.verify(&qca)?;
        if !verified {
            return Err(SrbError::VerificationFailed);
        }
        
        // 2. Emit events
        self.emit_event(Event::ResourceStored { qca: qca.clone() })?;
        
        // 3. Audit log
        self.audit.log_store(&qca, options.actor.as_ref())?;
        
        // 4. Cleanup (implicit via RAII)
        
        Ok(qca)
    }
}
```

---

## 2.2 retrieve_resource

### IPO Spec

```yaml
operation: retrieve_resource

input:
  parameters:
    qca: "&Qca"
    buffer: "&mut [u8]"
    options: "RetrieveOptions"
  
  validation:
    - qca_valid_format
    - buffer_sufficient_size
  
  authorization:
    - actor_can_read
  
  pre_conditions:
    - qca_exists
    - provider_reachable

process:
  steps:
    1: load_manifest
    2: select_provider
    3: read_chunks
    4: assemble_content
  
  provider_interaction:
    - route_by_health
    - read_with_fallback
    - handle_degraded_provider

output:
  verification:
    - hash_match
    - chunk_integrity
  
  events:
    - resource_retrieved(qca)
  
  audit:
    - log_retrieve_success
    - log_provider_used
  
  return:
    type: "Result<usize, SrbError>"
    success: bytes_read
    errors: [not_found, read_failed, verification_failed]
```

### Implementation

```rust
impl<const N: usize> SrbEngine<N> {
    
    pub fn retrieve_resource(
        &mut self,
        qca: &Qca,
        buffer: &mut [u8],
        options: RetrieveOptions,
    ) -> Result<usize, SrbError> {
        
        // ===== INPUT STAGE =====
        
        // 1. Validate QCA
        QcaParser::validate(qca)?;
        
        // 2. Policy check
        self.policy.validate_read(qca, &options)?;
        
        // 3. Authorization
        if let Some(ref actor) = options.actor {
            self.policy.check_read_permission(actor, qca)?;
        }
        
        // ===== PROCESS STAGE =====
        
        // 1. Load manifest
        let manifest = self.load_manifest(qca)?;
        
        // 2. Select provider (by health score)
        let provider = self.select_best_provider(&manifest)?;
        
        // 3. Read from provider
        let qca_str = QcaBuilder::render(qca)?;
        let size = provider.read(&qca_str, buffer)?;
        
        // ===== OUTPUT STAGE =====
        
        // 1. Verify integrity
        let computed_hash = crypto::hash::hash_bytes(&buffer[..size]);
        if computed_hash != manifest.content_hash {
            return Err(SrbError::HashMismatch);
        }
        
        // 2. Emit events
        self.emit_event(Event::ResourceRetrieved { qca: qca.clone() })?;
        
        // 3. Audit log
        self.audit.log_retrieve(qca, options.actor.as_ref())?;
        
        Ok(size)
    }
}
```

---

## 2.3 verify_resource

### IPO Spec

```yaml
operation: verify_resource

input:
  parameters:
    qca: "&Qca"
  
  validation:
    - qca_valid_format
  
  pre_conditions:
    - qca_exists

process:
  steps:
    1: load_manifest
    2: read_content
    3: compute_hash
    4: compare_hash
  
  note: "Hash từ QCA digest, không external"

output:
  verification:
    - hash_match_qca_digest
  
  events:
    - resource_verified(qca, result)
  
  audit:
    - log_verification
  
  return:
    type: "Result<bool, SrbError>"
    success: bool (true if match)
    errors: [not_found, read_failed, parse_failed]
```

### Implementation

```rust
impl<const N: usize> SrbEngine<N> {
    
    pub fn verify_resource(&mut self, qca: &Qca) 
        -> Result<bool, SrbError> 
    {
        // ===== INPUT STAGE =====
        
        // 1. Validate QCA
        let qca_ref = QcaParser::parse(&QcaBuilder::render(qca)?)?;
        
        // ===== PROCESS STAGE =====
        
        // 1. Extract expected hash from QCA digest
        let expected_hash = self.extract_hash_from_qca(&qca_ref)?;
        
        // 2. Read content
        let mut buffer = self.acquire_buffer()?;
        let size = self.core.retrieve(qca, &mut buffer)?;
        
        // 3. Compute actual hash
        let actual_hash = crypto::hash::hash_bytes(&buffer[..size]);
        
        // 4. Compare
        let match_result = actual_hash == expected_hash;
        
        // ===== OUTPUT STAGE =====
        
        // 1. Emit event
        self.emit_event(Event::ResourceVerified {
            qca: qca.clone(),
            result: match_result,
        })?;
        
        // 2. Audit
        self.audit.log_verification(qca, match_result)?;
        
        // 3. Release buffer
        self.release_buffer(buffer);
        
        Ok(match_result)
    }
}
```

---

# III. Hook System

## 3.1 Hook Architecture

```yaml
hook_system:
  pattern: observer
  
  hook_points:
    pre_store: "Trước khi store"
    post_store: "Sau khi store thành công"
    pre_retrieve: "Trước khi retrieve"
    post_retrieve: "Sau khi retrieve thành công"
    on_verify: "Khi verification hoàn tất"
    on_error: "Khi có lỗi xảy ra"
  
  hook_types:
    validation: "Input validation"
    transformation: "Data transformation"
    notification: "Event notification"
    integration: "External system integration"
```

### Hook Trait

```rust
// src/orch.rs

pub trait SrbHook {
    /// Hook name for debugging
    fn name(&self) -> &str;
    
    /// Pre-store hook
    fn pre_store(&mut self, data: &[u8], options: &StoreOptions) 
        -> Result<(), SrbError> {
        Ok(())
    }
    
    /// Post-store hook
    fn post_store(&mut self, qca: &Qca) 
        -> Result<(), SrbError> {
        Ok(())
    }
    
    /// Pre-retrieve hook
    fn pre_retrieve(&mut self, qca: &Qca) 
        -> Result<(), SrbError> {
        Ok(())
    }
    
    /// Post-retrieve hook
    fn post_retrieve(&mut self, qca: &Qca, data: &[u8]) 
        -> Result<(), SrbError> {
        Ok(())
    }
    
    /// Verification hook
    fn on_verify(&mut self, qca: &Qca, result: bool) 
        -> Result<(), SrbError> {
        Ok(())
    }
    
    /// Error hook
    fn on_error(&mut self, error: &SrbError) 
        -> Result<(), SrbError> {
        Ok(())
    }
}
```

---

## 3.2 Built-in Hooks

### HKTE Projection Hook

```yaml
hkte_hook:
  name: HkteProjectionHook
  trigger: post_store
  
  action:
    - extract_metadata(qca, data)
    - build_projection_event()
    - emit_to_hkte_index()
  
  fields_projected:
    - qca
    - content_type
    - size
    - timestamp
    - qpid (if bound)
    - receipt_id (if exists)
```

```rust
pub struct HkteProjectionHook {
    hkte_client: Option<HkteClient>,
}

impl SrbHook for HkteProjectionHook {
    fn name(&self) -> &str { "HKTE Projection" }
    
    fn post_store(&mut self, qca: &Qca) -> Result<(), SrbError> {
        if let Some(ref mut client) = self.hkte_client {
            let projection = ProjectionEvent {
                qca: qca.clone(),
                timestamp: get_timestamp(),
                // ... more fields
            };
            
            client.index(projection)?;
        }
        Ok(())
    }
}
```

---

### QIDE Binding Hook

```yaml
qide_hook:
  name: QideBindingHook
  trigger: post_store
  
  action:
    - check_qpid_option()
    - validate_qpid_via_qide()
    - create_qib()
    - persist_qib()
  
  conditional: "Only if qpid provided"
```

```rust
pub struct QideBindingHook {
    qide_plugin: QidePlugin,
}

impl SrbHook for QideBindingHook {
    fn name(&self) -> &str { "QIDE Binding" }
    
    fn post_store(&mut self, qca: &Qca) -> Result<(), SrbError> {
        // Check if qpid binding requested
        if let Some(ref qpid) = self.get_pending_qpid() {
            // Validate via QIDE
            if self.qide_plugin.validate(qpid)? {
                // Create QIB
                let qib = self.qide_plugin.create_qib(qpid, qca)?;
                
                // Persist
                self.qide_plugin.persist_qib(&qib)?;
            }
        }
        Ok(())
    }
}
```

---

### ACME Receipt Hook

```yaml
acme_hook:
  name: AcmeReceiptHook
  trigger: post_store
  
  action:
    - request_consensus(qca)
    - wait_for_receipt()
    - create_arb()
    - persist_arb()
  
  conditional: "Only if consensus requested"
  async: true
```

```rust
pub struct AcmeReceiptHook {
    acme_plugin: AcmePlugin,
}

impl SrbHook for AcmeReceiptHook {
    fn name(&self) -> &str { "ACME Receipt" }
    
    fn post_store(&mut self, qca: &Qca) -> Result<(), SrbError> {
        // Check if receipt requested
        if self.should_request_receipt() {
            // Request consensus
            let receipt = self.acme_plugin.request_receipt(qca)?;
            
            // Create ARB
            let arb = self.acme_plugin.create_arb(qca, &receipt)?;
            
            // Persist
            self.acme_plugin.persist_arb(&arb)?;
        }
        Ok(())
    }
}
```

---

## 3.3 Hook Registration

```rust
impl<const N: usize> SrbEngine<N> {
    
    pub fn register_hook(&mut self, hook: Box<dyn SrbHook>) 
        -> Result<(), SrbError> 
    {
        self.hooks.push(hook)?;
        Ok(())
    }
    
    /// Execute all pre-store hooks
    fn execute_pre_store_hooks(&mut self, data: &[u8], options: &StoreOptions) 
        -> Result<(), SrbError> 
    {
        for hook in &mut self.hooks {
            hook.pre_store(data, options)?;
        }
        Ok(())
    }
    
    /// Execute all post-store hooks
    fn execute_post_store_hooks(&mut self, qca: &Qca) 
        -> Result<(), SrbError> 
    {
        for hook in &mut self.hooks {
            hook.post_store(qca)?;
        }
        Ok(())
    }
}
```

---

# IV. Event System

## 4.1 Event Types

```yaml
event_types:
  resource_stored:
    fields:
      qca: Qca
      size: u64
      timestamp: u64
  
  resource_retrieved:
    fields:
      qca: Qca
      size: u64
      provider: String
  
  resource_verified:
    fields:
      qca: Qca
      result: bool
  
  qpid_bound:
    fields:
      qpid: String
      qca: Qca
      role: String
  
  receipt_bound:
    fields:
      receipt_id: String
      qca: Qca
      consensus_round: u64
  
  provider_degraded:
    fields:
      provider: String
      qca: Qca
      reason: String
  
  error_occurred:
    fields:
      operation: String
      error: SrbError
```

### Event Enum

```rust
#[derive(Debug, Clone)]
pub enum SrbEvent {
    ResourceStored { qca: Qca, size: u64, timestamp: u64 },
    ResourceRetrieved { qca: Qca, size: u64, provider: String },
    ResourceVerified { qca: Qca, result: bool },
    QpidBound { qpid: String, qca: Qca, role: String },
    ReceiptBound { receipt_id: String, qca: Qca, consensus_round: u64 },
    ProviderDegraded { provider: String, qca: Qca, reason: String },
    ErrorOccurred { operation: String, error: SrbError },
}
```

---

## 4.2 Event Bus

```rust
pub trait EventHandler {
    fn handle_event(&mut self, event: &SrbEvent) -> Result<(), SrbError>;
}

pub struct EventBus {
    handlers: Vec<Box<dyn EventHandler>>,
}

impl EventBus {
    pub fn emit(&mut self, event: SrbEvent) -> Result<(), SrbError> {
        for handler in &mut self.handlers {
            handler.handle_event(&event)?;
        }
        Ok(())
    }
    
    pub fn subscribe(&mut self, handler: Box<dyn EventHandler>) {
        self.handlers.push(handler);
    }
}
```

---

# V. Coordinator Logic

## 5.1 Provider Selection Strategy

```yaml
provider_selection:
  policy: deterministic_priority
  
  priority_order:
    1:
      type: immutable_local
      rationale: "Fastest, most reliable"
    
    2:
      type: trusted_local
      rationale: "Fast, audited"
    
    3:
      type: distributed
      rationale: "Decentralized, redundant"
    
    4:
      type: cloud
      rationale: "Scalable, last resort"
  
  tie_breaker: health_score
  
  fallback:
    enabled: true
    max_retries: 3
    backoff: exponential
```

### Implementation

```rust
impl<const N: usize> SrbEngine<N> {
    
    fn select_provider(&mut self, policy: &ProviderPolicy) 
        -> Result<&mut dyn StorageProvider, SrbError> 
    {
        // Sort providers by priority
        let mut candidates = self.get_providers_by_priority();
        
        // Filter by health
        candidates.retain(|p| p.health() >= policy.min_health);
        
        // Return first available
        candidates.first_mut()
            .ok_or(SrbError::NoProviderAvailable)
    }
    
    fn select_best_provider(&mut self, manifest: &CompactManifest) 
        -> Result<&mut dyn StorageProvider, SrbError> 
    {
        // Get provider list from manifest
        let provider_refs = &manifest.chunks[0].providers;
        
        // Sort by health score
        let mut sorted: Vec<_> = provider_refs.iter()
            .map(|pr| (pr, self.get_provider_health(&pr.prefix)))
            .collect();
        
        sorted.sort_by_key(|(_, health)| -*health as i16);
        
        // Return best
        let (best_ref, _) = sorted.first()
            .ok_or(SrbError::NoProviderAvailable)?;
        
        self.get_provider_by_prefix(&best_ref.prefix)
    }
}
```

---

## 5.2 Error Handling Strategy

```yaml
error_handling:
  pattern: explicit_errors
  
  error_categories:
    - input_validation
    - policy_violation
    - provider_failure
    - integrity_failure
    - authorization_failure
  
  propagation:
    - no_silent_failure
    - rollback_on_error
    - cleanup_resources
  
  recovery:
    - retry_transient_errors
    - fallback_to_alternate_provider
    - emit_degraded_event
```

---

# VI. Performance Optimization

## 6.1 Buffer Pool Management

```yaml
buffer_pool:
  sizes:
    small: 256_bytes
    medium: 1024_bytes
    large: 4096_bytes
  
  allocation:
    small: 8_buffers
    medium: 4_buffers
    large: 2_buffers
  
  strategy: pre_allocated_fixed_pool
  reuse: true
  zero_on_release: security_optional
```

---

## 6.2 Caching Strategy

```yaml
caching:
  manifest_cache:
    enabled: true
    max_entries: 256
    eviction: LRU
  
  qca_path_cache:
    enabled: true
    max_entries: 128
    eviction: LRU
  
  provider_health_cache:
    enabled: true
    ttl: 60_seconds
```

---

```yaml
seal:
  required: true
  signer: CRD
  date: "2026-02-27"
```
