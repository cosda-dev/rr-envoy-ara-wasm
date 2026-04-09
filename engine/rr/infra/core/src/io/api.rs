//! io/api.rs — API surface stub (HTTP/WebSocket, IPO-pass Phase 1).

/// API request envelope (JSON-serializable in Phase 2).
#[derive(Debug, Clone, Copy)]
pub struct ApiRequest {
    pub dna_id: &'static str,
    pub actor_id: u64,
    pub tick: u64,
}

/// API response envelope.
#[derive(Debug, Clone, Copy)]
pub struct ApiResponse {
    pub trace_id: u64,
    pub exit_code: u8,
}

/// Receive API request — Phase 1 IPO-pass.
pub fn receive(_buf: &[u8]) -> Option<ApiRequest> {
    None // Phase 2: deserialize JSON/msgpack
}

/// Send API response — Phase 1 IPO-pass.
pub fn send(_resp: &ApiResponse, _out: &mut [u8]) -> usize {
    0 // Phase 2: serialize + write
}
