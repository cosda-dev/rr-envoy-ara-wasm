//! RAC Engine Infrastructure - I/O Layer
//!
//! This crate provides production-ready implementations of RAC (Remote Actor Call)
//! core components:
//!
//! - **Transport Layer**: MCP message transport with carrier-only semantics
//! - **Serialization**: Base64 encoding/decoding for opaque envelope transport
//! - **Gateway Implementation**: Concrete RAC gateway with full state machine
//! - **Adapter**: RAC-over-MCP adapter for federated call routing
//! - **Ledger**: Replay detection and call recording
//!
//! # Architecture
//!
//! ```text
//! Actor Layer
//!     ↓
//! RAC Gateway (validate + execute)
//!     ↓
//! RAC-over-MCP Adapter (serialize/deserialize)
//!     ↓
//! MCP Transport (carrier-only)
//!     ↓
//! Network
//! ```
//!
//! # Examples
//!
//! Creating and executing a RAC call:
//!
//! ```ignore
//! use rac_engine_infra_io::gateway::ConcreteRacGateway;
//! use rac_engine_infra_io::adapter::ConcreteRacAdapter;
//!
//! let gateway = ConcreteRacGateway::new("gateway-a".to_string());
//! let adapter = ConcreteRacAdapter::new(transport, serializer, "gateway-a".to_string());
//!
//! // Receive call from network
//! let envelope = adapter.receive_call(Duration::from_secs(5)).await?;
//!
//! // Validate and execute
//! let result = gateway.validate_and_execute(envelope).await?;
//! ```

pub mod types;
pub mod transport;
pub mod serialization;
pub mod gateway;
pub mod adapter;

// Re-export common types
pub use transport::{McpTransport, TransportError, TransportAck, McpMessage};
pub use serialization::{RacSerializer, SerializationError};
pub use gateway::{RacGateway, GatewayError};
pub use adapter::{RacOverMcpAdapter, AdapterError};

#[cfg(feature = "bin")]
pub mod bin {
    pub mod gateway;
}
