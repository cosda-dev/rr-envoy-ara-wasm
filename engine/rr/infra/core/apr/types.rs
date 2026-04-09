#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApoHeader {
    pub version: u8,
    pub apo_id: [u8; 32],
    pub prev_apo_id: [u8; 32],
    pub timestamp: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApoState {
    pub pre_root: [u8; 32],
    pub post_root: [u8; 32],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApoTransportEvidence {
    pub bundle_id: [u8; 32],
    pub merkle_root: [u8; 32],
    pub bytes_sent: u64,
    pub chunk_count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApoHookSnapshot {
    pub hook_count: u32,
    pub hook_failures: u32,
    pub last_error_code: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Apo {
    pub header: ApoHeader,
    pub state: ApoState,
    pub transport: ApoTransportEvidence,
    pub hooks: ApoHookSnapshot,
}
