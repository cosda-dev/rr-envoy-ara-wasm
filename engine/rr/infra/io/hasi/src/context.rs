//! context.rs — RouterContext (pre-dispatch authority context)
//!
//! Extracts and binds the RouterContext from a PipelinePacket.
//! Validated by `atd::sync::AuthorityCell` (stub until AuthorityCell ships).
//!
//! Canonical fields (hasi-spec.v1):
//!   - aid              : ActorID
//!   - authority_scope  : [RB, RAC, MOMENT, TUBE]
//!   - dim_snapshot     : hash
//!   - remaining_energy : u64
//!   - evidence_chain   : [Evidence]
//!
//! NOTE: Renamed from ExecutionContext → RouterContext (2026-03-28)
//!       to avoid clash with hacetime::types::ExecutionContext (CEP/WASM runtime context).
//!       RouterContext = pre-dispatch authority context (no_std, stack-allocated).
//!       hacetime ExecutionContext = execution-time WASM context (std, heap-allocated).


use rr_infra_dna::aid::ActorKind;
use rr_infra_dna::{Aid, AuthorityLevel};

// ── Authority scope flags (bitfield, no alloc) ────────────────────────────────

/// HASI authority scope — declared by actor in RAC envelope.
/// Packed as u8 bitfield: RB=bit0, RAC=bit1, MOMENT=bit2, TUBE=bit3
#[derive(Debug, Clone, Copy, Default)]
pub struct AuthorityScope(pub u8);

impl AuthorityScope {
    pub const RB: u8 = 0b0001;
    pub const RAC: u8 = 0b0010;
    pub const MOMENT: u8 = 0b0100;
    pub const TUBE: u8 = 0b1000;

    #[inline]
    pub fn has_rb(&self) -> bool {
        self.0 & Self::RB != 0
    }
    #[inline]
    pub fn has_rac(&self) -> bool {
        self.0 & Self::RAC != 0
    }
    #[inline]
    pub fn has_moment(&self) -> bool {
        self.0 & Self::MOMENT != 0
    }
    #[inline]
    pub fn has_tube(&self) -> bool {
        self.0 & Self::TUBE != 0
    }
}

// ── DIM snapshot (compact, no alloc) ─────────────────────────────────────────

/// DIM (Data ID Matrix) snapshot — 32-byte hash anchor.
/// Full DIM integration pending DIM engine.
#[derive(Debug, Clone, Copy, Default)]
pub struct DimSnapshot(pub [u8; 32]);

// ── Evidence entry (inline, no alloc) ────────────────────────────────────────

/// Single evidence entry in the chain.
#[derive(Debug, Clone, Copy)]
pub struct EvidenceEntry {
    pub gate_label: &'static str,
    pub passed: bool,
    pub epoch: u64,
}

/// Evidence chain — fixed capacity, stack-allocated (max 8 gates).
pub struct EvidenceChain {
    entries: [EvidenceEntry; 8],
    len: usize,
}

impl EvidenceChain {
    pub const fn new() -> Self {
        Self {
            entries: [EvidenceEntry {
                gate_label: "",
                passed: false,
                epoch: 0,
            }; 8],
            len: 0,
        }
    }

    #[inline]
    pub fn push(&mut self, entry: EvidenceEntry) {
        if self.len < 8 {
            self.entries[self.len] = entry;
            self.len += 1;
        }
    }

    #[inline]
    pub fn entries(&self) -> &[EvidenceEntry] {
        &self.entries[..self.len]
    }
}

// ── RouterContext ─────────────────────────────────────────────────────────────

/// RouterContext — pre-dispatch authority context for the HASI pipeline.
///
/// Built by HasiRouter from the decoded RAC envelope.
/// Stack-allocated, no_std, zero heap.
///
/// Scope: pre-dispatch only (decode → gate → route).
/// NOT the same as hacetime::types::ExecutionContext (WASM runtime context).
///
/// Evidence chain records gate passage trail → forwarded to ALR after dispatch.
pub struct RouterContext {
    pub aid: Aid<'static>,
    pub aid_raw: u64,
    pub authority_scope: AuthorityScope,
    pub authority_level: AuthorityLevel,
    pub dim_snapshot: DimSnapshot,
    pub remaining_energy: u64,
    pub nonce: u128,
    pub epoch: u64,
    pub evidence: EvidenceChain,
}

impl RouterContext {
    pub fn from_packet(
        aid_raw: u64,
        scope_bits: u8,
        authority_level: AuthorityLevel,
        dim_hash: [u8; 32],
        remaining_energy: u64,
        nonce: u128,
        epoch: u64,
    ) -> Self {
        let aid_placeholder = Aid::new(ActorKind::Alliah, "unknown");
        Self {
            aid: aid_placeholder,
            aid_raw: aid_raw,
            authority_scope: AuthorityScope(scope_bits),
            authority_level,
            dim_snapshot: DimSnapshot(dim_hash),
            remaining_energy,
            nonce,
            epoch,
            evidence: EvidenceChain::new(),
        }
    }

    #[inline]
    pub fn record_gate(&mut self, gate: &'static str, passed: bool) {
        self.evidence.push(EvidenceEntry {
            gate_label: gate,
            passed,
            epoch: self.epoch,
        });
    }
}

/// Backward-compat alias — remove after T3C updates references.
pub type ExecutionContext = RouterContext;