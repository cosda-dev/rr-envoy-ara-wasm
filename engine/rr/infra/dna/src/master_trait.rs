//! RoyalPartnerDNA — DNA Master Trait (CRD-Sealed v2.0)
//!
//! SEALED RULES (CRD audit 2026-03-22):
//!
//!   DNA MUST contain:
//!     ✅ capability declaration (fn abstract, no body)
//!     ✅ authority constraint (required_astc, required_authority)
//!     ✅ RC contract binding (rc_frame_id)
//!     ✅ IO schema hint (io_schema)
//!     ✅ hook declaration (hooks list)
//!     ✅ CAEM IPO+PEG mapping
//!
//!   DNA MUST NOT contain:
//!     ❌ runtime logic
//!     ❌ authority enforcement
//!     ❌ orchestration / control flow
//!     ❌ state machine
//!
//!   All execution MUST go through: CKA → NKC → RC → APA → Poly Ledger
//!
//! DNA = Reality Seed. Kernel = Execution. Never conflate.


// ── Primitive types (injected by rr-infra-dna) ───────────────────────────────

pub use crate::aid::Aid;
pub use crate::authority::AuthorityLevel;

/// Opaque payload type — Partner declares concrete impl.
pub trait Payload: AsRef<[u8]> {}

/// Opaque output type — Partner declares concrete impl.
pub trait Output: AsRef<[u8]> {}

// ── ASTC — Authority State Token + Context ────────────────────────────────────

/// ASTC (Authority State Token + Context).
/// Carries: actor_id, authority_level, asc_weight, signature, tick.
/// DNA declares *which* ASTC profile is required — Kernel validates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AstcProfile {
    /// Minimum authority level (L1_nano..L4_gov).
    pub min_level: AuthorityLevel,
    /// Minimum ASC consensus weight [0.0..1.0].
    pub min_asc_weight_x100: u8, // x100 to avoid f32 in no_std
    /// Whether TEE attestation is required.
    pub tee_required: bool,
}

// ── IO Schema hint ────────────────────────────────────────────────────────────

/// Minimal schema descriptor for CAEM IPO binding.
#[derive(Debug, Clone, Copy)]
pub struct IoSchema {
    /// Human-readable input type label (e.g. "SIO.finance.transfer_request")
    pub input_type: &'static str,
    /// Human-readable output type label
    pub output_type: &'static str,
    /// Max input size hint (bytes, 0 = unbounded)
    pub max_input: u32,
    /// Max output size hint
    pub max_output: u32,
}

// ── Hook declaration ──────────────────────────────────────────────────────────

/// Hookpoint declaration — DNA lists which hooks it exposes.
/// Actual hook logic lives in rr-infra-core/hooks, not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookPoint {
    PreExecute,
    PostExecute,
    OnError,
    OnShutdown,
    /// Custom partner hook (registered via fan.vibe.ext.hook).
    Custom(&'static str),
}

// ── CAEM IPO+PEG descriptor ───────────────────────────────────────────────────

/// CAEM IPO model descriptor for this DNA.
/// Used by CAEM to build the execution map graph.
#[derive(Debug, Clone, Copy)]
pub struct IpoDescriptor {
    pub input_source: &'static str,  // "RAC" | "API" | "ABI"
    pub process_mode: &'static str,  // "RC_BOUND" | "DIRECT"
    pub output_target: &'static str, // "ALR" | "RAC" | "STREAM"
}

/// CAEM PEG model descriptor.
#[derive(Debug, Clone, Copy)]
pub struct PegDescriptor {
    /// Port types this DNA accepts.
    pub ports: &'static [&'static str], // ["RAC.A2A", "ABI.CKA", "API.HTTP"]
    /// Execute engine location.
    pub executor: &'static str, // "NKC.ARE" | "NKC.TEE"
    /// Gate: authority check profile.
    pub gate: AstcProfile,
}

// ── Error type ────────────────────────────────────────────────────────────────

pub trait DnaError: core::fmt::Debug {}

// ── RoyalPartnerDNA — THE MASTER TRAIT (CRD-Sealed) ──────────────────────────

/// **DNA Master Trait — Reality Seed.**
///
/// Implement this to declare an APE/Partner identity in Cosda.
/// Do NOT add execution logic here — that belongs in Kernel / RC.
///
/// Required (abstract — Partner MUST implement):
///   - `execute_logic`        : business logic body (called BY RC engine, not directly)
///   - `dna_id`               : unique DNA identifier
///   - `version`              : semver string
///   - `owner_ao`             : owning Allio org id
///   - `required_astc`        : ASTC profile this DNA needs
///   - `required_authority`   : minimum AuthorityLevel
///   - `rc_frame_id`          : RC frame to load for execution
///   - `io_schema`            : IPO schema hint
///   - `hooks`                : declared hook points
///   - `ipo`                  : CAEM IPO descriptor
///   - `peg`                  : CAEM PEG descriptor
pub trait RoyalPartnerDNA {
    // ── Associated types ──────────────────────────────────────────────────────

    type In: Payload;
    type Out: Output;
    type Err: DnaError;

    // ── B1: Identity (abstract) ───────────────────────────────────────────────

    /// Unique DNA identifier.
    /// Format: "<namespace>.<name>.<version>" e.g. "finance.processor.v1"
    fn dna_id(&self) -> &'static str;

    /// SemVer version string.
    fn version(&self) -> &'static str;

    /// Owning Allio org actor id.
    fn owner_ao(&self) -> &'static str;

    // ── B2: Authority Constraint (abstract) ──────────────────────────────────

    /// ASTC profile required for execution.
    /// Kernel validates caller ASTC against this before RC execute.
    fn required_astc(&self) -> AstcProfile;

    /// Minimum authority level required.
    fn required_authority(&self) -> AuthorityLevel;

    // ── B3: RC Contract Binding (abstract) ───────────────────────────────────

    /// RC Frame id to load.
    /// Kernel CKA uses this to call rc_loader(rc_frame_id).
    fn rc_frame_id(&self) -> &'static str;

    /// Optional RC ruleset profile override.
    fn ruleset_profile(&self) -> Option<&'static str> {
        None
    }

    // ── B4: IO Schema (abstract) ──────────────────────────────────────────────

    /// IO schema hint for CAEM IPO binding + validation.
    fn io_schema(&self) -> IoSchema;

    // ── B5: Hook Declaration (abstract) ──────────────────────────────────────

    /// Declare which hook points this DNA exposes.
    /// Kernel registers these with HRH on DNA load.
    fn hooks(&self) -> &'static [HookPoint];

    // ── B6: CAEM IPO Descriptor (abstract) ───────────────────────────────────

    /// CAEM IPO model for this DNA — used to build execution map graph.
    fn ipo(&self) -> IpoDescriptor;

    // ── B7: CAEM PEG Descriptor (abstract) ───────────────────────────────────

    /// CAEM PEG model for this DNA.
    fn peg(&self) -> PegDescriptor;

    // ── B8: Execute Logic (abstract) — CALLED BY RC ENGINE ONLY ──────────────

    /// Core business logic.
    ///
    /// ⚠️  This function is NEVER called directly by Partner code.
    ///    It is called ONLY by the RC execution engine inside CKA → NKC → RC.
    ///    Partners implement the body; Kernel controls invocation.
    ///
    /// Constraints (enforced by RC engine):
    ///   - MUST be deterministic
    ///   - MUST NOT escalate authority
    ///   - MUST NOT perform raw I/O (use hace_io via kernel slot)
    ///   - MUST NOT panic (return Err)
    fn execute_logic(&self, input: &Self::In) -> Result<Self::Out, Self::Err>;

    // ── Derived: Capability fingerprint ──────────────────────────────────────

    /// Compute capability fingerprint for SDM/RAC registration.
    /// Default impl: combines dna_id + version + rc_frame_id.
    /// Partners may override for custom fingerprint.
    fn capability_fingerprint(&self) -> [u8; 32] {
        // Simple XOR-fold over dna_id + version bytes (no_std, no sha2 dep here)
        let mut out = [0u8; 32];
        let iter = self
            .dna_id()
            .as_bytes()
            .iter()
            .chain(self.version().as_bytes())
            .chain(self.rc_frame_id().as_bytes());
        for (i, &b) in iter.enumerate() {
            out[i % 32] ^= b.wrapping_add(i as u8);
        }
        out
    }
}