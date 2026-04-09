//! ipo.rs — IPO Gate Trait + PassThrough Stub
//!
//! IPO = Input → Process → Output  (CAEM execution model)
//! PEG = Port  → Execute → Gate    (compatible with Actor/Allia)
//!
//! PassThrough pattern:
//!   Used for pipeline stages not yet built (ACE, HKCS, RSME).
//!   PipelinePacket flows unchanged — zero overhead, zero panic.
//!   Replace PassThrough with real impl when engine is ready.
//!
//!   "pass/ignore" — the P branch of IPO (pass when no rule fires).


// ── PipelinePacket — the unit flowing through the HASI pipeline ──────────────

/// Opaque packet carried through the HASI pipeline stages.
///
/// Wraps the raw RAC envelope bytes + routing metadata.
/// Each stage may read and annotate; never allocated (slice-based).
#[derive(Debug, Clone, Copy)]
pub struct PipelinePacket<'a> {
    /// Raw RAC envelope bytes (immutable through pipeline).
    pub raw: &'a [u8],
    /// Resolved route (set by RfnResolver stage, None before).
    pub route: Option<crate::rfn_resolver::RfnRoute>,
    /// Authority level of the calling actor (extracted from envelope).
    pub actor_level: rr_infra_dna::AuthorityLevel,
    /// Actor ID (8-byte compact form).
    pub actor_id: u64,
    /// Nonce for replay protection.
    pub nonce: u128,
    /// Declared authority scope (RB/RAC/MOMENT/TUBE bitfield).
    pub scope_bits: u8,
    /// Remaining execution energy budget from envelope.
    pub remaining_energy: u64,
    /// Token epoch for causality and replay-window checks.
    pub epoch: u64,
}

// ── IpoGate — pipeline stage contract ────────────────────────────────────────

/// IPO Gate — every pipeline stage implements this trait.
///
/// Stages:
///   1. HasiRouter   (real impl)          — decode + route
///   2. AceGate      (phase-1 impl)       — constitution check
///   3. HkcsGate     (phase-1 impl)       — capability check
///   4. RfnResolver  (real impl)          — resolve rfn path
///   5. Dispatcher   (real impl)          — execute + emit evidence
pub trait IpoGate<'a> {
    /// Error type emitted when this gate rejects a packet.
    type GateError: core::fmt::Debug;

    /// Process the packet through this stage.
    ///
    /// Returns `Ok(packet)` to continue pipeline (pass).
    /// Returns `Err(e)` to halt and report.
    fn process(&self, packet: PipelinePacket<'a>) -> Result<PipelinePacket<'a>, Self::GateError>;

    /// Gate label — used in evidence chain entries.
    fn gate_label(&self) -> &'static str;
}

// ── PassThrough — IPO stub for unbuilt engines ────────────────────────────────

/// PassThrough IPO stub.
///
/// Forwards PipelinePacket unchanged.
/// Zero logic, zero allocation, zero panic surface.
///
/// Replace this with the real gate impl when the engine ships.
///
/// Used by:
///   - Optional temporary gates in future rollout phases.
pub struct PassThrough {
    pub label: &'static str,
}

impl PassThrough {
    #[inline(always)]
    pub const fn new(label: &'static str) -> Self {
        Self { label }
    }
}

impl<'a> IpoGate<'a> for PassThrough {
    type GateError = core::convert::Infallible;

    #[inline(always)]
    fn process(&self, packet: PipelinePacket<'a>) -> Result<PipelinePacket<'a>, Self::GateError> {
        // IPO "pass/ignore" branch — engine not yet built, forward unchanged
        Ok(packet)
    }

    #[inline(always)]
    fn gate_label(&self) -> &'static str {
        self.label
    }
}

// ── Pipeline error ────────────────────────────────────────────────────────────

/// Unified pipeline error — wraps gate-level rejection.
#[derive(Debug)]
pub enum PipelineError {
    /// Packet was rejected at a named gate.
    Rejected { gate: &'static str, code: u8 },
    /// Packet was malformed (decode failure).
    Malformed,
    /// RFN route could not be resolved.
    UnresolvableRoute,
    /// Dispatcher reported execution failure.
    ExecFailed,
}