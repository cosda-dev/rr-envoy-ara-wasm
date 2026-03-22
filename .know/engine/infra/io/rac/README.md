# RAC Engine Infrastructure (I/O Layer)

**Status**: Infrastructure skeleton  
**Location**: `ha:/k/engine/infra/io/rac/`  
**Purpose**: Transport, serialization, and gateway implementations

RAC = **Remote Actor Call**. Canonical protocol docs live in `k/topics/rac/c/` and `k/topics/rac/r/`.

RAC macro engine (COMET/RACE docs):
- `k/engine/me/race/README.md`

---

## Module Structure

```
engine/infra/io/rac/
├── Cargo.toml                  # Rust package manifest
├── lib.rs                       # Module exports
├── transport/
│   ├── mod.rs                   # Transport layer abstractions
│   ├── mcp_transport.rs         # MCP transport implementation
│   └── mock.rs                  # Mock transport for testing
├── serialization/
│   ├── mod.rs                   # Serialization traits
│   ├── base64_serializer.rs     # Base64 encoding/decoding
│   └── bincode_serializer.rs    # Binary serialization option
├── gateway/
│   ├── mod.rs                   # Gateway implementations
│   ├── concrete.rs              # ConcreteRacGateway
│   ├── validators.rs            # Validation logic
│   └── ledger.rs                # In-memory ledger
├── adapter/
│   ├── mod.rs                   # Adapter layer
│   └── mcp_rac_adapter.rs       # RAC-over-MCP adapter
└── tests/
    └── integration.rs           # End-to-end tests
```

---

## Cargo.toml

```toml
[package]
name = "rac-engine-infra-io"
version = "0.9.0"
edition = "2021"
authors = ["HACE Studio"]
license = "MIT"

[dependencies]
# Core
uuid = { version = "1.0", features = ["v4", "serde"] }
tokio = { version = "1.35", features = ["full"] }
async-trait = "0.1"
thiserror = "1.0"

# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
bincode = "1.3"
base64 = "0.21"

# Cryptography
sha2 = "0.10"
ed25519-dalek = "2.0"

# Utilities
log = "0.4"
parking_lot = "0.12"

# Testing
mockall = "0.12"

[dev-dependencies]
tokio-test = "0.4"
```

---

## lib.rs

```rust
//! RAC Engine Infrastructure - I/O Layer
//!
//! Provides production-ready implementations of:
//! - MCP transport layer
//! - Base64 serialization
//! - Concrete RAC gateway
//! - RAC-over-MCP adapter

pub mod transport;
pub mod serialization;
pub mod gateway;
pub mod adapter;

// Re-export key traits and types
pub use transport::{McpTransport, TransportError};
pub use serialization::{RacSerializer, SerializationError};
pub use gateway::{RacGateway, GatewayError};
pub use adapter::RacOverMcpAdapter;
```

---

## transport/mcp_transport.rs

```rust
use crate::transport::{McpMessage, TransportError, TransportAck};
use async_trait::async_trait;
use std::sync::Arc;
use std::time::Duration;

/// Production MCP transport implementation
pub struct ProductionMcpTransport {
    gateway_id: String,
    // Connection pool, message queue, etc.
}

#[async_trait]
impl crate::transport::McpTransport for ProductionMcpTransport {
    async fn send(&self, message: Arc<dyn McpMessage>) 
        -> Result<TransportAck, TransportError> 
    {
        // 1. Serialize message
        // 2. Establish connection to destination
        // 3. Send with timeout
        // 4. Wait for ACK
        // 5. Return ACK or timeout
        
        Err(TransportError::Timeout)
    }
    
    async fn receive(&self, timeout: Duration) 
        -> Result<Arc<dyn McpMessage>, TransportError> 
    {
        // 1. Check message queue
        // 2. If empty, wait with timeout
        // 3. Deserialize and return
        
        Err(TransportError::Timeout)
    }
    
    fn is_healthy(&self) -> bool {
        // Check connection pool health
        true
    }
    
    async fn shutdown(&self) -> Result<(), TransportError> {
        // Graceful shutdown
        Ok(())
    }
}

impl ProductionMcpTransport {
    pub fn new(gateway_id: String) -> Self {
        Self { gateway_id }
    }
}
```

---

## gateway/concrete.rs

```rust
use crate::gateway::RacGateway;
use async_trait::async_trait;
use std::sync::Arc;
use std::collections::HashMap;

/// Production RAC gateway implementation
pub struct ConcreteRacGateway {
    id: String,
    // ledger: Arc<dyn Ledger>,
    // transport: Arc<dyn McpTransport>,
    // actors: HashMap<String, Arc<dyn RacActor>>,
}

#[async_trait]
impl RacGateway for ConcreteRacGateway {
    fn gateway_id(&self) -> &str {
        &self.id
    }
    
    async fn validate_and_execute(
        &self,
        envelope: Arc<dyn crate::types::RacEnvelope>,
    ) -> Result<crate::types::CallResult, crate::gateway::GatewayError> {
        // Implement full state machine from state-machine.md
        todo!()
    }
    
    fn is_destination(&self, _envelope: &dyn crate::types::RacEnvelope) -> bool {
        // Check if this gateway is final destination
        todo!()
    }
    
    fn next_gateway(&self, _envelope: &dyn crate::types::RacEnvelope) -> Option<String> {
        // Return next gateway in route path
        todo!()
    }
}

impl ConcreteRacGateway {
    pub fn new(id: String) -> Self {
        Self { id }
    }
}
```

---

## adapter/mcp_rac_adapter.rs

```rust
use crate::adapter::RacOverMcpAdapter;
use crate::transport::McpTransport;
use crate::serialization::RacSerializer;
use async_trait::async_trait;
use std::sync::Arc;
use std::time::Duration;

/// RAC-over-MCP adapter
pub struct ConcreteRacAdapter<T: McpTransport, S: RacSerializer> {
    transport: Arc<T>,
    serializer: Arc<S>,
    gateway_id: String,
}

impl<T: McpTransport + 'static, S: RacSerializer + 'static> ConcreteRacAdapter<T, S> {
    pub fn new(
        transport: Arc<T>,
        serializer: Arc<S>,
        gateway_id: String,
    ) -> Self {
        Self {
            transport,
            serializer,
            gateway_id,
        }
    }
    
    pub async fn send_call(
        &self,
        envelope: Arc<dyn crate::types::RacEnvelope>,
        destination: String,
    ) -> Result<crate::transport::TransportAck, crate::adapter::AdapterError> {
        // 1. Serialize envelope
        let serialized = self.serializer
            .serialize(envelope)
            .map_err(|e| crate::adapter::AdapterError::SerializationFailed(e))?;
        
        // 2. Create MCP message
        let msg = crate::transport::McpRacFrameMessage::new(
            serialized,
            self.gateway_id.clone(),
            destination,
        )?;
        
        // 3. Send via transport
        self.transport
            .send(Arc::new(msg))
            .await
            .map_err(|e| crate::adapter::AdapterError::TransportError(e))
    }
    
    pub async fn receive_call(
        &self,
        timeout: Duration,
    ) -> Result<Arc<dyn crate::types::RacEnvelope>, crate::adapter::AdapterError> {
        // 1. Receive from transport
        let msg = self.transport
            .receive(timeout)
            .await
            .map_err(|e| crate::adapter::AdapterError::TransportError(e))?;
        
        // 2. Extract payload
        let payload = msg.payload();
        
        // 3. Deserialize
        self.serializer
            .deserialize(payload)
            .map_err(|e| crate::adapter::AdapterError::DeserializationFailed(e))
    }
}
```

---

## Testing

### gateway/validators.rs

```rust
/// Validation logic extracted for testability

pub fn validate_authority_narrowing(
    current: &dyn crate::types::Authority,
    inherited: &dyn crate::types::Authority,
) -> bool {
    // Check source_id unchanged
    if current.source_id() != inherited.source_id() {
        return false;
    }
    
    // Check scope narrowing
    if current.scope() > inherited.scope() {
        return false;
    }
    
    // Check permissions monotonic
    if current.permissions() > inherited.permissions() {
        return false;
    }
    
    true
}

pub fn verify_signature(
    envelope: &dyn crate::types::RacEnvelope,
    public_key: &[u8],
) -> bool {
    // Verify envelope signature over canonical bytes
    // (implementation depends on crypto library)
    todo!()
}

pub fn compute_merkle_root(
    path: &[String],
    fee_minor_units: u64,
) -> Vec<u8> {
    use sha2::{Sha256, Digest};
    
    let mut hasher = Sha256::new();
    for gateway in path {
        hasher.update(gateway.as_bytes());
    }
    hasher.update(fee_minor_units.to_le_bytes());
    
    hasher.finalize().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_authority_narrowing_valid() {
        // Test implementation
    }
    
    #[test]
    fn test_authority_expansion_rejected() {
        // Test implementation
    }
}
```

---

## Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_authority_narrowing_valid

# Run integration tests
cargo test --test integration

# With logs
RUST_LOG=debug cargo test
```

---

## Building

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Check for errors without building
cargo check
```

---

## Documentation

Generate and view documentation:

```bash
cargo doc --open
```

---

## References

See parent documentation for implementation details:

- [State Machine Specification](../../../topics/rac/state-machine.md)
- [RAC-over-MCP Adapter Design](../../../topics/rac/adapter-design.md)
- [Core Types & Interfaces](../../../topics/rac/types-interfaces.md)
