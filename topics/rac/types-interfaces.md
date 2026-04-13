# RAC Core Types & Interfaces

**Status**: Reference API  
**Language**: Rust  
**Purpose**: Core trait definitions and data structures for RAC system

---

## Overview

This document defines the primary interfaces and types that all RAC implementations must follow. These abstractions decouple:

- **Actor layer**: Business logic (what to execute)
- **RAC layer**: Call routing, validation, federation
- **MCP layer**: Message transport, carrier-only semantics

---

## Call Identification

### CallId (UUID wrapper, deterministic derivation)

```rust
use uuid::Uuid;

pub type CallId = Uuid;

impl CallId {
    /// Derive call identifier deterministically (retry-safe).
    /// Authoritative formula lives in: `k/topics/rac/r/canonical-envelope-spec.ail`.
    pub fn derive(material: &[u8]) -> CallId {
        use sha2::Digest as _;
        let digest = sha2::Sha256::digest(material);
        let mut bytes = [0u8; 16];
        bytes.copy_from_slice(&digest[..16]);
        Uuid::from_bytes(bytes)
    }
    
    /// Parse from string (for deserialization)
    pub fn from_str(s: &str) -> Result<CallId, uuid::Error> {
        Uuid::parse_str(s)
    }
}

/// Example usage:
/// let call_id = CallId::derive(b"actor||scope||intent_hash||nonce");
```

**Invariant**: Same input ⇒ same `call_id` (idempotent retries); ledger uses `call_id` for replay detection.

---

## Authority System

### Authority Trait

```rust
pub trait Authority: Send + Sync + Clone {
    /// Source actor identifier (immutable across hops)
    fn source_id(&self) -> &str;
    
    /// Scope of authority (global → regional → local)
    fn scope(&self) -> Scope;
    
    /// Permission bits (decreases with narrowing)
    fn permissions(&self) -> u64;
    
    /// Check if this authority permits a given action
    fn permits(&self, action: &str) -> bool {
        // Default: delegate to permission bits
        // Specific implementations may override
        true
    }
}
```

### Scope Enumeration

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scope {
    /// Global authority (widest scope)
    Global = 3,
    
    /// Regional authority (e.g., geographic region)
    Regional = 2,
    
    /// Local authority (e.g., single domain)
    Local = 1,
    
    /// Subdomain authority (narrowest scope)
    LocalSubdomain = 0,
}

impl Scope {
    /// Check if this scope is broader than another
    pub fn is_broader_than(&self, other: &Scope) -> bool {
        (*self as u8) > (*other as u8)
    }
    
    /// Check if this scope is a narrowing of another
    pub fn is_narrowing_of(&self, other: &Scope) -> bool {
        (*self as u8) <= (*other as u8)
    }
}

/// Scopes ordered: Global > Regional > Local > LocalSubdomain
```

### Concrete Authority Implementation

```rust
#[derive(Clone, Debug)]
pub struct ConcreteAuthority {
    source_id: String,
    scope: Scope,
    permissions: u64,
}

impl Authority for ConcreteAuthority {
    fn source_id(&self) -> &str {
        &self.source_id
    }
    
    fn scope(&self) -> Scope {
        self.scope
    }
    
    fn permissions(&self) -> u64 {
        self.permissions
    }
}

impl ConcreteAuthority {
    pub fn new(source_id: String, scope: Scope, permissions: u64) -> Self {
        Self {
            source_id,
            scope,
            permissions,
        }
    }
    
    /// Narrow authority (must verify this operation is safe)
    pub fn narrow_to_scope(&self, new_scope: Scope) -> Result<Self, AuthorityError> {
        if !new_scope.is_narrowing_of(&self.scope) {
            return Err(AuthorityError::AuthorityExpansion);
        }
        
        // Permission bits decrease with narrowing
        let narrowed_permissions = self.permissions & 0x0F; // Example mask
        
        Ok(Self {
            source_id: self.source_id.clone(),
            scope: new_scope,
            permissions: narrowed_permissions,
        })
    }
}

#[derive(Debug)]
pub enum AuthorityError {
    AuthorityExpansion,
    InvalidScope,
}
```

---

## RAC Envelope

### RacEnvelope Trait

```rust
pub trait RacEnvelope: Send + Sync {
    /// Unique call identifier
    fn call_id(&self) -> CallId;
    
    /// Canonical serialization (deterministic, for signing)
    fn serialize(&self) -> Vec<u8>;
    
    /// Source actor identifier
    fn source_id(&self) -> &str;
    
    /// Cryptographic signature over canonical envelope bytes
    fn signature(&self) -> &[u8];
    
    /// Current authority delegated by this call
    fn authority(&self) -> Arc<dyn Authority>;
    
    /// Federation planning data (out-of-band).
    /// Canonical envelope carries only a Merkle commitment (`federation_merkle`) when federation is enabled.
    fn route_path(&self) -> &[String];
    
    /// Payload bytes (opaque to carrier/adapter)
    fn params(&self) -> &[u8];
    
    /// Creation timestamp for expiry checking
    fn timestamp(&self) -> i64;
    
    /// Call TTL in milliseconds (0 = no expiry)
    fn ttl_ms(&self) -> u64;
    
    /// Byte size (for fee computation)
    fn byte_size(&self) -> usize {
        self.serialize().len()
    }
    
    /// Check if call expired
    fn is_expired(&self) -> bool {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        
        if self.ttl_ms() == 0 {
            return false; // No expiry
        }
        
        (now - self.timestamp()) as u64 > self.ttl_ms()
    }
}
```

### Concrete Envelope Implementation

```rust
use serde::{Serialize, Deserialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConcreteRacEnvelope {
    /// Unique call identifier
    pub call_id: String,
    
    /// Source actor
    pub source_id: String,
    
    /// Envelope signature (covers canonical envelope bytes)
    pub signature: Vec<u8>,
    
    /// Authority in this call
    pub authority: ConcreteAuthority,
    
    /// Federation path (planning / policy sidecar; not carried as a hop list in the canonical envelope)
    pub route_path: Vec<String>,
    
    /// Call parameters (opaque binary)
    pub params: Vec<u8>,
    
    /// Creation timestamp (ms since epoch)
    pub timestamp_ms: i64,
    
    /// TTL (0 = no expiry)
    pub ttl_ms: u64,
}

impl RacEnvelope for ConcreteRacEnvelope {
    fn call_id(&self) -> CallId {
        CallId::from_str(&self.call_id)
            .unwrap_or_default()
    }
    
    fn serialize(&self) -> Vec<u8> {
        // Canonical, deterministic encoding MUST follow the byte-level spec.
        // Do not use JSON/serde for canonical fields.
        todo!("manual canonical encoding per spec")
    }
    
    fn source_id(&self) -> &str {
        &self.source_id
    }
    
    fn signature(&self) -> &[u8] {
        &self.signature
    }
    
    fn authority(&self) -> Arc<dyn Authority> {
        Arc::new(self.authority.clone())
    }
    
    fn route_path(&self) -> &[String] {
        &self.route_path
    }
    
    fn params(&self) -> &[u8] {
        &self.params
    }
    
    fn timestamp(&self) -> i64 {
        self.timestamp_ms
    }
    
    fn ttl_ms(&self) -> u64 {
        self.ttl_ms
    }
}

impl ConcreteRacEnvelope {
    pub fn new(
        source_id: String,
        authority: ConcreteAuthority,
        route_path: Vec<String>,
        params: Vec<u8>,
    ) -> Self {
        let call_id = CallId::derive(&params).to_string();
        let timestamp_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        
        let mut envelope = Self {
            call_id,
            source_id,
            signature: Vec::new(), // Placeholder
            authority,
            route_path,
            params,
            timestamp_ms,
            ttl_ms: 30_000, // 30 second default
        };
        
        // Sign the envelope
        envelope.signature = sign_envelope(&envelope);
        envelope
    }
}
```

---

## Actor System

### RacActor Trait

```rust
#[async_trait::async_trait]
pub trait RacActor: Send + Sync {
    /// Actor identifier (human-readable)
    fn actor_id(&self) -> &str;
    
    /// Execute a call within this actor's authority
    /// 
    /// Called only after RAC Gateway validates envelope.
    /// Never called directly from user code or MCP layer.
    async fn execute(
        &self,
        envelope: Arc<dyn RacEnvelope>,
    ) -> Result<Vec<u8>, ActorError>;
    
    /// Check if this actor can handle a call
    /// (Optional optimization; gateway may call this)
    fn can_handle(&self, envelope: &dyn RacEnvelope) -> bool {
        // Default: gateway decides
        true
    }
}

#[derive(Debug)]
pub enum ActorError {
    UnknownAction,
    PermissionDenied,
    InternalError(String),
    Timeout,
}
```

### Concrete Actor Example

```rust
pub struct ExampleActor {
    id: String,
    authority: Arc<dyn Authority>,
}

#[async_trait::async_trait]
impl RacActor for ExampleActor {
    fn actor_id(&self) -> &str {
        &self.id
    }
    
    async fn execute(
        &self,
        envelope: Arc<dyn RacEnvelope>,
    ) -> Result<Vec<u8>, ActorError> {
        // 1. Gateway has already validated authority
        // 2. We just execute the call
        
        // Parse params
        let action_bytes = envelope.params();
        let action_str = String::from_utf8_lossy(action_bytes);
        
        // Execute according to action
        let response = match action_str.as_ref() {
            "GREET" => {
                format!("Hello from {}", self.actor_id())
                    .into_bytes()
            }
            "ECHO" => action_bytes.to_vec(),
            _ => return Err(ActorError::UnknownAction),
        };
        
        Ok(response)
    }
}
```

---

## Gateway System

### RacGateway Trait

```rust
#[async_trait::async_trait]
pub trait RacGateway: Send + Sync {
    /// Gateway identifier
    fn gateway_id(&self) -> &str;
    
    /// Validate and execute an envelope
    /// Returns call result or error (with ledger side-effects)
    async fn validate_and_execute(
        &self,
        envelope: Arc<dyn RacEnvelope>,
    ) -> Result<CallResult, GatewayError>;
    
    /// Check if this is the final destination for a call
    fn is_destination(&self, envelope: &dyn RacEnvelope) -> bool;
    
    /// Get next gateway in federation path
    fn next_gateway(&self, envelope: &dyn RacEnvelope) -> Option<String>;
}

pub struct CallResult {
    pub call_id: CallId,
    pub status: CallStatus,
    pub response: Vec<u8>,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallStatus {
    Success,
    Failed,
    Timeout,
    Forwarded,
}

#[derive(Debug)]
pub enum GatewayError {
    ReplayDetected,
    InvalidSignature,
    AuthorityExpansion,
    ActorNotFound,
    RouteError(String),
    ExecutionError(String),
}
```

### Concrete Gateway Implementation (Skeleton)

```rust
pub struct ConcreteRacGateway {
    id: String,
    ledger: Arc<Ledger>,
    transport: Arc<dyn McpTransport>,
    actors: HashMap<String, Arc<dyn RacActor>>,
}

#[async_trait::async_trait]
impl RacGateway for ConcreteRacGateway {
    fn gateway_id(&self) -> &str {
        &self.id
    }
    
    async fn validate_and_execute(
        &self,
        envelope: Arc<dyn RacEnvelope>,
    ) -> Result<CallResult, GatewayError> {
        let call_id = envelope.call_id();
        
        // 1. RECEIVED state
        if self.ledger.contains_call(&call_id) {
            return Err(GatewayError::ReplayDetected);
        }
        
        // 2. SIGNATURE_VERIFIED state
        if !self.verify_signature(&envelope) {
            return Err(GatewayError::InvalidSignature);
        }
        
        // 3. AUTHORITY_CHECKED state
        let narrowed_authority = self.validate_authority(&envelope)?;
        
        // 4. PATH_SEALED state
        let merkle_root = self.seal_merkle(&envelope)?;
        
        // 5. FEE_COMPUTED state
        let fee = self.compute_fee(&envelope)?;
        
        // 6. ROUTE_DECISION state
        if !self.is_destination(&envelope) {
            // Forward to next gateway
            return self.forward_call(&envelope).await;
        }
        
        // 7. DELIVERING state (execute locally)
        let actor_id = envelope.source_id();
        let actor = self.actors
            .get(actor_id)
            .ok_or(GatewayError::ActorNotFound)?;
        
        let response = actor
            .execute(envelope.clone())
            .await
            .map_err(|e| GatewayError::ExecutionError(format!("{:?}", e)))?;
        
        // 8. COMMITTED state
        self.ledger.record_call(
            &call_id,
            &self.id,
            &narrowed_authority,
            fee,
            &merkle_root,
        )?;
        
        Ok(CallResult {
            call_id,
            status: CallStatus::Success,
            response,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as i64,
        })
    }
    
    fn is_destination(&self, envelope: &dyn RacEnvelope) -> bool {
        let route = envelope.route_path();
        route.is_empty() || 
        route.last().map_or(false, |gw| gw == self.gateway_id())
    }
    
    fn next_gateway(&self, envelope: &dyn RacEnvelope) -> Option<String> {
        let route = envelope.route_path();
        let current_index = route.iter()
            .position(|gw| gw == self.gateway_id())?;
        
        route.get(current_index + 1).cloned()
    }
    
    // Helper methods (sign check, authority narrowing, etc.)
    fn verify_signature(&self, envelope: &dyn RacEnvelope) -> bool {
        // Pseudocode: verify RC-T signature
        true
    }
    
    fn validate_authority(&self, envelope: &dyn RacEnvelope) 
        -> Result<Arc<dyn Authority>, GatewayError> 
    {
        // Pseudocode: ensure authority narrowing valid
        Ok(envelope.authority())
    }
    
    fn seal_merkle(&self, envelope: &dyn RacEnvelope) 
        -> Result<Vec<u8>, GatewayError> 
    {
        // Pseudocode: compute Merkle root
        Ok(Vec::new())
    }
    
    fn compute_fee(&self, envelope: &dyn RacEnvelope) 
        -> Result<f64, GatewayError> 
    {
        let base_fee = 1.0;
        let hop_fee = 0.5 * envelope.route_path().len() as f64;
        let byte_fee = 0.001 * envelope.byte_size() as f64;
        Ok(base_fee + hop_fee + byte_fee)
    }
    
    async fn forward_call(&self, envelope: &dyn RacEnvelope) 
        -> Result<CallResult, GatewayError> 
    {
        // Pseudocode: forward to next gateway via adapter
        Ok(CallResult {
            call_id: envelope.call_id(),
            status: CallStatus::Forwarded,
            response: Vec::new(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as i64,
        })
    }
}
```

---

## Ledger System

### Ledger Trait

```rust
pub trait Ledger: Send + Sync {
    /// Check if call_id already exists in ledger (replay detection)
    fn contains_call(&self, call_id: &CallId) -> bool;
    
    /// Record a successful call execution
    fn record_call(
        &self,
        call_id: &CallId,
        gateway_id: &str,
        authority: &dyn Authority,
        fee: f64,
        merkle_root: &[u8],
    ) -> Result<(), LedgerError>;
    
    /// Retrieve call metadata
    fn get_call(&self, call_id: &CallId) -> Option<LedgerEntry>;
    
    /// List recent calls
    fn list_calls(&self, limit: usize) -> Vec<LedgerEntry>;
}

pub struct LedgerEntry {
    pub call_id: CallId,
    pub gateway_id: String,
    pub authority: String,
    pub fee: f64,
    pub merkle_root: Vec<u8>,
    pub timestamp: i64,
}

#[derive(Debug)]
pub enum LedgerError {
    WriteError(String),
    AlreadyExists,
}
```

### In-Memory Ledger (Example)

```rust
use std::collections::HashMap;
use parking_lot::RwLock;

pub struct InMemoryLedger {
    entries: RwLock<HashMap<CallId, LedgerEntry>>,
}

impl Ledger for InMemoryLedger {
    fn contains_call(&self, call_id: &CallId) -> bool {
        self.entries.read().contains_key(call_id)
    }
    
    fn record_call(
        &self,
        call_id: &CallId,
        gateway_id: &str,
        authority: &dyn Authority,
        fee: f64,
        merkle_root: &[u8],
    ) -> Result<(), LedgerError> {
        let mut entries = self.entries.write();
        
        if entries.contains_key(call_id) {
            return Err(LedgerError::AlreadyExists);
        }
        
        entries.insert(
            *call_id,
            LedgerEntry {
                call_id: *call_id,
                gateway_id: gateway_id.to_string(),
                authority: authority.source_id().to_string(),
                fee,
                merkle_root: merkle_root.to_vec(),
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_millis() as i64,
            },
        );
        
        Ok(())
    }
    
    fn get_call(&self, call_id: &CallId) -> Option<LedgerEntry> {
        self.entries.read().get(call_id).cloned()
    }
    
    fn list_calls(&self, limit: usize) -> Vec<LedgerEntry> {
        self.entries.read()
            .values()
            .cloned()
            .take(limit)
            .collect()
    }
}
```

---

## Transport System

### McpTransport Trait

```rust
#[async_trait::async_trait]
pub trait McpTransport: Send + Sync {
    /// Send a message, block until ACK or timeout
    async fn send(&self, message: Arc<dyn McpMessage>) 
        -> Result<TransportAck, TransportError>;
    
    /// Receive a message with timeout
    async fn receive(&self, timeout: Duration) 
        -> Result<Arc<dyn McpMessage>, TransportError>;
    
    /// Check if transport is healthy
    fn is_healthy(&self) -> bool;
    
    /// Graceful shutdown
    async fn shutdown(&self) -> Result<(), TransportError>;
}

pub struct TransportAck {
    pub message_id: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone)]
pub enum TransportError {
    Timeout,
    ConnectionError(String),
    GatewayUnreachable(String),
    NetworkError(String),
}
```

---

## Version History

- **v1.0** (Era 5): Core types and interfaces
  - RacEnvelope, Authority, RacActor, RacGateway
  - Ledger system
  - Transport abstractions

---

## References

- [RAC System Architecture](architecture.md)
- [State Machine Specification](state-machine.md)
- [RAC-over-MCP Adapter Design](adapter-design.md)
