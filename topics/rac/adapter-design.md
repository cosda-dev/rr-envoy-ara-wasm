# RAC-over-MCP Adapter Design

**Status**: Reference Implementation  
**Language**: Rust (skeleton)  
**Purpose**: Serialize/deserialize RAC envelopes for MCP transport

---

## Overview

The RAC-over-MCP Adapter bridges two semantic domains:

- **RAC Layer**: Full zero-trust validation, authority control, cryptographic signatures
- **MCP Layer**: Pure transport, carrier-only semantics, no payload inspection

The adapter's sole responsibility: opaque serialization/deserialization.

```
RAC Domain              Adapter              MCP Domain
┌──────────┐           ┌──────────┐         ┌──────────┐
│ Envelope │           │Serializer│         │ MCP Msg  │
│ (Rust    │──────────▶│ (base64) │────────▶│ (bytes & │
│ struct)  │◀──────────│(deserial)│◀────────│ metadata)│
└──────────┘           └──────────┘         └──────────┘
                      Zero modification
```

## Architectural Principles

### 1. Carrier-Only Transport
- **MCP Channel**: Cannot inspect RAC envelope content
- **MCP Rules**: Apply to message envelope only (not RAC payload)
- **MCP Middleware**: No RAC validation, no authority enforcement

### 2. Opaque Serialization
```
RAC Envelope (Rust struct)
         │
         │ serialize()
         ↓
[Base64-encoded bytes]
         │
         │ wrap in MCP message
         ↓
MCP Message (carrier format)
         │
         │ unwrap (carrier-aware only)
         ↓
[Base64-encoded bytes]
         │
         │ deserialize()
         ↓
RAC Envelope (identical struct)
```

**Invariant**: `deserialize(serialize(envelope)) == envelope`

### 3. No Tool Execution
- Adapter **never** executes RAC calls
- Adapter **never** accesses actor methods
- Only RAC Gateway executes; only after validation

### 4. No Authority Leak
- Authority information never visible to MCP layer
- No authority headers, no permission propagation
- Adapter treats authorization as opaque

---

## Core Types

### RacEnvelope Trait

```rust
use std::sync::Arc;
use uuid::Uuid;

pub type CallId = Uuid;
// NOTE: `call_id` is intended to be derived deterministically (retry-safe),
// not generated randomly (no UUIDv4 guidance in canon).

pub trait RacEnvelope: Send + Sync {
    /// Unique call identifier (prevents replay)
    fn call_id(&self) -> CallId;
    
    /// Canonical byte representation (for signing/verification)
    fn serialize(&self) -> Vec<u8>;
    
    /// Source actor identifier
    fn source_id(&self) -> &str;
    
    /// Cryptographic signature over canonical envelope bytes
    fn signature(&self) -> &[u8];
    
    /// Authority in this call
    fn authority(&self) -> &Authority;
    
    /// Federation planning data (out-of-band).
    /// Canonical envelope carries only a Merkle commitment when federation is enabled.
    fn route_path(&self) -> &[String];
    
    /// Byte size for fee computation
    fn byte_size(&self) -> usize {
        self.serialize().len()
    }
}

pub struct Authority {
    pub source_id: String,
    pub scope: Scope,          // global, regional, local
    pub permissions: u64,      // bitflags
}

pub enum Scope {
    Global,
    Regional,
    Local,
    LocalSubdomain(String),
}
```

### McpMessage Trait

```rust
pub trait McpMessage: Send + Sync {
    /// Message type identifier (e.g., "rac_frame")
    fn message_type(&self) -> &str;
    
    /// Raw payload bytes (opaque to MCP layer)
    fn payload(&self) -> &[u8];
    
    /// Message metadata (timestamps, sequence numbers, etc.)
    fn metadata(&self) -> Option<&MessageMetadata>;
}

pub struct MessageMetadata {
    pub timestamp: i64,
    pub sequence_number: u64,
    pub source_gateway: String,
    pub destination_gateway: String,
}

/// Constant for RAC message type
pub const MCP_RAC_TYPE: &str = "rac_frame";
```

### Transport Interface

```rust
#[async_trait::async_trait]
pub trait McpTransport: Send + Sync {
    /// Send an MCP message, blocking until ACK or timeout
    async fn send(&self, message: Arc<dyn McpMessage>) 
        -> Result<SendAck, TransportError>;
    
    /// Receive an MCP message with timeout
    async fn receive(&self, timeout: Duration) 
        -> Result<Arc<dyn McpMessage>, TransportError>;
    
    /// Check transport status
    fn is_healthy(&self) -> bool;
    
    /// Graceful shutdown
    async fn shutdown(&self) -> Result<(), TransportError>;
}

#[derive(Debug, Clone)]
pub struct SendAck {
    pub message_id: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone)]
pub enum TransportError {
    Timeout,
    ConnectionError(String),
    SerializationError(String),
    GatewayUnreachable(String),
}
```

---

## Serializer Implementation

### ConcreteRacEnvelopeSerializer

```rust
use base64::{engine::general_purpose, Engine as _};
use serde::{Serialize, Deserialize};

pub struct ConcreteRacEnvelopeSerializer;

impl ConcreteRacEnvelopeSerializer {
    /// Serialize RAC envelope to base64 string
    pub fn serialize_to_base64(
        envelope: Arc<dyn RacEnvelope>
    ) -> Result<String, SerializationError> {
        // 1. Get canonical bytes from envelope
        let canonical_bytes = envelope.serialize();
        
        // 2. Verify non-empty
        if canonical_bytes.is_empty() {
            return Err(SerializationError::EmptyEnvelope);
        }
        
        // 3. Encode to base64
        let encoded = general_purpose::STANDARD
            .encode(&canonical_bytes);
        
        Ok(encoded)
    }
    
    /// Deserialize base64 string to RAC envelope
    pub fn deserialize_from_base64(
        encoded: &str,
        factory: Arc<dyn RacEnvelopeFactory>
    ) -> Result<Arc<dyn RacEnvelope>, SerializationError> {
        // 1. Decode from base64
        let canonical_bytes = general_purpose::STANDARD
            .decode(encoded)
            .map_err(|e| 
                SerializationError::Base64DecodeFailed(e.to_string())
            )?;
        
        // 2. Verify non-empty
        if canonical_bytes.is_empty() {
            return Err(SerializationError::EmptyEnvelope);
        }
        
        // 3. Use factory to reconstruct envelope
        // (factory knows the actual struct type)
        factory.deserialize_bytes(&canonical_bytes)
    }
}

#[derive(Debug)]
pub enum SerializationError {
    EmptyEnvelope,
    Base64EncodeFailed(String),
    Base64DecodeFailed(String),
    InvalidEnvelopeStructure(String),
    SignatureMissing,
    EnvelopeVerificationFailed,
}

/// Factory pattern for envelope reconstruction
pub trait RacEnvelopeFactory: Send + Sync {
    fn deserialize_bytes(
        &self, 
        bytes: &[u8]
    ) -> Result<Arc<dyn RacEnvelope>, SerializationError>;
}
```

### Example Concrete Envelope

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConcreteRacEnvelope {
    pub call_id: String,           // UUID as string
    pub source_id: String,
    pub signature: Vec<u8>,         // RC-T
    pub authority: AuthorityData,
    pub route_path: Vec<String>,
    pub params: Vec<u8>,            // Call parameters
    pub timestamp: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuthorityData {
    pub source_id: String,
    pub scope: String,              // "global", "regional", "local"
    pub permissions: u64,
}

impl RacEnvelope for ConcreteRacEnvelope {
    fn call_id(&self) -> CallId {
        Uuid::parse_str(&self.call_id)
            .unwrap_or_default()
    }
    
    fn serialize(&self) -> Vec<u8> {
        // Use deterministic serialization (e.g., bincode, protobuf)
        serde_json::to_vec(self)
            .expect("serialization should never fail for valid struct")
    }
    
    fn source_id(&self) -> &str {
        &self.source_id
    }
    
    fn signature(&self) -> &[u8] {
        &self.signature
    }
    
    fn authority(&self) -> &Authority {
        // Convert AuthorityData to Authority trait object
        todo!()
    }
    
    fn route_path(&self) -> &[String] {
        &self.route_path
    }
}
```

---

## MCP Message Wrapper

### McpRacFrameMessage

```rust
pub struct McpRacFrameMessage {
    pub message_id: String,
    pub rac_payload: String,        // base64-encoded RAC envelope
    pub source_gateway: String,
    pub destination_gateway: String,
    pub timestamp: i64,
    pub sequence_number: u64,
}

impl McpMessage for McpRacFrameMessage {
    fn message_type(&self) -> &str {
        MCP_RAC_TYPE
    }
    
    fn payload(&self) -> &[u8] {
        self.rac_payload.as_bytes()
    }
    
    fn metadata(&self) -> Option<&MessageMetadata> {
        Some(&MessageMetadata {
            timestamp: self.timestamp,
            sequence_number: self.sequence_number,
            source_gateway: self.source_gateway.clone(),
            destination_gateway: self.destination_gateway.clone(),
        })
    }
}

impl McpRacFrameMessage {
    pub fn new(
        rac_envelope: Arc<dyn RacEnvelope>,
        source_gateway: String,
        destination_gateway: String,
    ) -> Result<Self, SerializationError> {
        let rac_payload = ConcreteRacEnvelopeSerializer
            ::serialize_to_base64(rac_envelope)?;
        
        Ok(Self {
            message_id: Uuid::new_v4().to_string(),
            rac_payload,
            source_gateway,
            destination_gateway,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as i64,
            sequence_number: 0,
        })
    }
}
```

---

## Adapter Orchestration

### RacOverMcpAdapter

```rust
pub struct RacOverMcpAdapter {
    transport: Arc<dyn McpTransport>,
    serializer: Arc<ConcreteRacEnvelopeSerializer>,
    factory: Arc<dyn RacEnvelopeFactory>,
    local_gateway_id: String,
}

impl RacOverMcpAdapter {
    pub async fn send_call(
        &self,
        envelope: Arc<dyn RacEnvelope>,
        destination_gateway: String,
    ) -> Result<SendAck, AdapterError> {
        // 1. Create MCP message from RAC envelope
        let mcp_msg = McpRacFrameMessage::new(
            envelope,
            self.local_gateway_id.clone(),
            destination_gateway,
        )
        .map_err(|e| AdapterError::SerializationFailed(e))?;
        
        // 2. Send via transport (blocks until ACK or timeout)
        let ack = self.transport
            .send(Arc::new(mcp_msg))
            .await
            .map_err(|e| AdapterError::TransportError(e))?;
        
        Ok(ack)
    }
    
    pub async fn receive_call(
        &self,
        timeout: Duration,
    ) -> Result<Arc<dyn RacEnvelope>, AdapterError> {
        // 1. Receive MCP message
        let mcp_msg = self.transport
            .receive(timeout)
            .await
            .map_err(|e| AdapterError::TransportError(e))?;
        
        // 2. Verify message type is RAC
        if mcp_msg.message_type() != MCP_RAC_TYPE {
            return Err(AdapterError::WrongMessageType);
        }
        
        // 3. Deserialize RAC envelope from payload
        let payload_str = String::from_utf8(
            mcp_msg.payload().to_vec()
        )
        .map_err(|e| 
            AdapterError::PayloadDecodeFailed(e.to_string())
        )?;
        
        let envelope = ConcreteRacEnvelopeSerializer
            ::deserialize_from_base64(&payload_str, self.factory.clone())
            .map_err(|e| AdapterError::DeserializationFailed(e))?;
        
        Ok(envelope)
    }
}

#[derive(Debug)]
pub enum AdapterError {
    SerializationFailed(SerializationError),
    DeserializationFailed(SerializationError),
    TransportError(TransportError),
    PayloadDecodeFailed(String),
    WrongMessageType,
    UnexpectedState(String),
}
```

---

## Integration Example

### Sender Side (RAC Server → MCP Channel)

```rust
pub struct RacServerMcpBridge {
    adapter: Arc<RacOverMcpAdapter>,
}

impl RacServerMcpBridge {
    pub async fn forward_call_to_gateway(
        &self,
        envelope: Arc<dyn RacEnvelope>,
        next_gateway: String,
    ) -> Result<(), BridgeError> {
        // 1. Send via adapter (blocks until ACK)
        let ack = self.adapter
            .send_call(envelope, next_gateway)
            .await
            .map_err(|e| BridgeError::SendFailed(e))?;
        
        // 2. Log ACK
        log::info!("Call forwarded, ACK: {:?}", ack);
        
        Ok(())
    }
}

// Usage:
// let call = create_rac_call(...);
// bridge.forward_call_to_gateway(call, "gateway-b").await?;
```

### Receiver Side (MCP Channel → RAC Gateway)

```rust
pub struct RacGatewayMcpBridge {
    adapter: Arc<RacOverMcpAdapter>,
    gateway: Arc<dyn RacGateway>,
}

impl RacGatewayMcpBridge {
    pub async fn receive_and_validate(
        &self,
        timeout: Duration,
    ) -> Result<(), BridgeError> {
        // 1. Receive envelope from MCP channel
        let envelope = self.adapter
            .receive_call(timeout)
            .await
            .map_err(|e| BridgeError::ReceiveFailed(e))?;
        
        // 2. Pass to RAC gateway for validation and execution
        self.gateway
            .validate_and_execute(envelope)
            .await
            .map_err(|e| BridgeError::ValidationFailed(e))?;
        
        Ok(())
    }
}

// Usage:
// loop {
//   let result = bridge.receive_and_validate(Duration::from_secs(30)).await;
//   if let Err(e) = result { log::error!("Bridge error: {:?}", e); }
// }
```

---

## Error Handling

### Serialization Errors
- Empty envelope → reject immediately (hard fail)
- Base64 encoding/decoding → transport layer (NETWORK error)
- Invalid envelope structure → deserialization factory responsibility

### Network Errors
- Timeout → retry with exponential backoff (soft fail)
- Connection error → switch to fallback transport (soft fail)
- Destination unreachable → emit TIMEOUT event (soft fail)

### Safety Invariants
- **No envelope modification**: Binary identical before/after serialization
- **No authority leakage**: Authority never logged, never printed
- **Idempotent**: Serialization/deserialization always safe to retry

---

## Testing Strategy

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_serialization_round_trip() {
        let envelope = create_test_envelope();
        
        let encoded = ConcreteRacEnvelopeSerializer
            ::serialize_to_base64(envelope.clone()).unwrap();
        
        let decoded = ConcreteRacEnvelopeSerializer
            ::deserialize_from_base64(&encoded, factory.clone()).unwrap();
        
        assert_eq!(envelope.call_id(), decoded.call_id());
        assert_eq!(envelope.serialize(), decoded.serialize());
    }
    
    #[test]
    fn test_empty_envelope_rejected() {
        let empty_envelope = Arc::new(EmptyRacEnvelope);
        
        let result = ConcreteRacEnvelopeSerializer
            ::serialize_to_base64(empty_envelope);
        
        assert!(matches!(result, Err(SerializationError::EmptyEnvelope)));
    }
    
    #[tokio::test]
    async fn test_mcp_send_forward() {
        let mock_transport = MockMcpTransport::new();
        let adapter = RacOverMcpAdapter::new(
            Arc::new(mock_transport),
            Arc::new(ConcreteRacEnvelopeSerializer),
            factory.clone(),
            "gateway-a".to_string(),
        );
        
        let envelope = create_test_envelope();
        let result = adapter.send_call(envelope, "gateway-b".to_string()).await;
        
        assert!(result.is_ok());
    }
}
```

### Integration Tests

```rust
#[tokio::test]
async fn test_end_to_end_rac_over_mcp() {
    // Create sender and receiver adapters
    let sender = RacOverMcpAdapter::new(...);
    let receiver = RacOverMcpAdapter::new(...);
    
    // Create call
    let envelope = create_test_envelope();
    
    // Send from sender
    let send_result = sender
        .send_call(envelope.clone(), "gateway-b".to_string())
        .await;
    assert!(send_result.is_ok());
    
    // Receive on receiver
    let received = receiver
        .receive_call(Duration::from_secs(5))
        .await;
    assert!(received.is_ok());
    
    // Verify envelope unchanged
    assert_eq!(
        envelope.call_id(),
        received.unwrap().call_id()
    );
}
```

---

## Performance Characteristics

| Operation | Time | Space | Notes |
|-----------|------|-------|-------|
| Serialize (base64) | ~100µs | O(n) | Linear in envelope size |
| Deserialize (base64) | ~100µs | O(n) | Linear in envelope size |
| MCP send (with ACK) | ~50ms | O(1) | Network dependent |
| MCP receive (with timeout) | ~10ms-timeout | O(n) | Network dependent |
| Full round-trip | ~200ms | O(n) | 2x serialization + network |

---

## Version History

- **v0.9** (Era 5): Reference implementation skeleton
  - Base64 serialization
  - Factory pattern for envelope construction
  - Mock transport for testing
  - Error handling framework

---

## References

- [RAC System Architecture](architecture.md)
- [State Machine Specification](state-machine.md)
- [Core Types & Interfaces](types-interfaces.md)
