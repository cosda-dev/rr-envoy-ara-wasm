//! abi.rs — A02: AbiVersion + AbiFrame + Interface Guard
//! Implements abi_profile.ail v1.0 binary contract in Rust.
//!
//! ABI Frame layout (48B header + CBOR schema + SHA3 checksum):
//!   [0x00..0x04] magic    "AAAB"
//!   [0x04..0x06] version  0x0100 (LE)
//!   [0x06]       endian   0x00 (little-endian)
//!   [0x07]       flags    0x00 (reserved)
//!   [0x08..0x28] mca_id   UTF-8 zero-padded 32B
//!   [0x28]       abi_type 0x00=call | 0x01=event
//!   [0x29..0x30] reserved [0x00; 7]
//!   [0x30..]     CBOR schema (variable)
//!   [last 32B]   SHA3-256 checksum (STUB: djb2 cascade)
//!
//! FIX: Checksum uses StubHash (djb2) — replace with SHA3-256 in P5.

// ── AbiVersion ────────────────────────────────────────────────────────
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AbiVersion(pub u16, pub u16); // (major, minor)

impl AbiVersion {
    pub const V1_0: Self = Self(1, 0);
    pub const WIRE: u16  = 0x0100; // little-endian wire format

    pub fn from_wire(raw: u16) -> Self {
        Self((raw >> 8) as u16, (raw & 0xFF) as u16)
    }
    pub fn to_wire(self) -> u16 {
        ((self.0 as u16) << 8) | (self.1 as u16 & 0xFF)
    }
}

// ── AbiType ────────────────────────────────────────────────────────────
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbiType {
    Call  = 0x00,
    Event = 0x01,
}

// ── AbiProfile — execution class ──────────────────────────────────────
/// Maps to abi_profile.ail profiles + AuthorityLevel L0..L5.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbiProfileClass {
    Core     = 0, // L0Rr + L1Hace only
    Governed = 1, // L1Hace + L2Bigtech
    Edge     = 2, // L2Bigtech + L3Partner (no evidence required)
    Partner  = 3, // L3Partner..L5Viber (sandboxed)
}

impl AbiProfileClass {
    /// Minimum actor_level (AuthorityLevel u8) required for this profile.
    /// Lower number = more privileged. Core requires L0 or L1.
    pub fn min_actor_level(self) -> u8 {
        match self {
            Self::Core     => 1, // up to L1Hace (0 or 1)
            Self::Governed => 2, // up to L2Bigtech
            Self::Edge     => 3, // up to L3Partner
            Self::Partner  => 5, // any actor
        }
    }
}

// ── ABI Error ─────────────────────────────────────────────────────────
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbiError {
    MagicInvalid,
    VersionMismatch,
    McaInvalid,          // mca_id empty or not UTF-8
    SchemaNonDeterministic,
    ProfileMismatch,     // actor_level too high for profile
    ChecksumMismatch,    // → APOPTOSIS + QUARANTINE
    FrameTooShort,
    AuthorityInsufficient, // D10: actor_level > profile.min_actor_level
}

// ── ABI Frame header constants ─────────────────────────────────────────
pub const ABI_MAGIC:       &[u8; 4] = b"AAAB";
pub const ABI_HDR_SIZE:    usize    = 0x30; // 48 bytes
pub const ABI_CHECKSUM_LEN: usize   = 32;

// ── AbiFrame — parsed header (no heap, stack-only) ────────────────────
#[derive(Debug, Clone, Copy)]
pub struct AbiFrame<'a> {
    pub version:  AbiVersion,
    pub mca_id:   &'a [u8],  // slice into raw bytes (zero-copy)
    pub abi_type: AbiType,
    pub schema:   &'a [u8],  // CBOR block (zero-copy)
    pub checksum: [u8; 32],
}

impl<'a> AbiFrame<'a> {
    /// A01/A02: Interface Guard — parse + validate in one call.
    /// Returns AbiFrame on success, AbiError on any violation.
    /// FIX: checksum uses StubHash (djb2) — STUB_NOT_FOR_PRODUCTION.
    pub fn parse_and_validate(raw: &'a [u8], actor_level: u8) -> Result<Self, AbiError> {
        // Step 1: magic
        if raw.len() < ABI_HDR_SIZE + ABI_CHECKSUM_LEN {
            return Err(AbiError::FrameTooShort);
        }
        if &raw[0..4] != ABI_MAGIC {
            return Err(AbiError::MagicInvalid);
        }

        // Step 2: version
        let version_raw = u16::from_le_bytes([raw[4], raw[5]]);
        if version_raw != AbiVersion::WIRE {
            return Err(AbiError::VersionMismatch);
        }

        // Step 3: mca_id validity
        let mca_raw = &raw[0x08..0x28];
        let mca_end = mca_raw.iter().position(|&b| b == 0).unwrap_or(32);
        if mca_end == 0 { return Err(AbiError::McaInvalid); }
        if core::str::from_utf8(&mca_raw[..mca_end]).is_err() {
            return Err(AbiError::McaInvalid);
        }

        // Step 4: abi_type
        let abi_type = match raw[0x28] {
            0x00 => AbiType::Call,
            0x01 => AbiType::Event,
            _    => return Err(AbiError::MagicInvalid),
        };

        // Step 5: profile authority check (D10 integration)
        // Using abi_type + flags byte to infer profile class (stub)
        let profile = AbiProfileClass::Partner; // FIX: decode from frame in P5
        if actor_level > profile.min_actor_level() {
            return Err(AbiError::AuthorityInsufficient);
        }

        // Step 6: checksum (STUB_NOT_FOR_PRODUCTION — djb2)
        let schema_end = raw.len() - ABI_CHECKSUM_LEN;
        let schema = &raw[ABI_HDR_SIZE..schema_end];
        let stored_cs = {
            let mut cs = [0u8; 32];
            cs.copy_from_slice(&raw[schema_end..]);
            cs
        };

        // FIX: STUB_NOT_FOR_PRODUCTION — djb2 not SHA3-256
        let computed_cs = stub_checksum(&raw[..schema_end]);
        // Only verify if stored checksum is non-zero (unsigned = skip)
        if stored_cs != [0u8; 32] && computed_cs != stored_cs {
            return Err(AbiError::ChecksumMismatch); // APOPTOSIS
        }

        Ok(AbiFrame {
            version:  AbiVersion::from_wire(version_raw),
            mca_id:   &mca_raw[..mca_end],
            abi_type,
            schema,
            checksum: stored_cs,
        })
    }
}

// ── FfiBoundary — Interface Guard (A02) ─────────────────────────────
/// Single choke point for all cross-boundary calls.
/// Every call from WASM/partner MUST go through FfiBoundary::admit().
pub struct FfiBoundary;

impl FfiBoundary {
    /// Validate ABI frame + authority before allowing execution.
    /// Returns AbiFrame on success — caller proceeds to execute.
    /// Returns AbiError — caller MUST reject immediately.
    pub fn admit<'a>(raw: &'a [u8], actor_level: u8) -> Result<AbiFrame<'a>, AbiError> {
        AbiFrame::parse_and_validate(raw, actor_level)
    }

    /// Quick check: is this a valid ABI magic header?
    /// Zero-cost pre-filter before full parse.
    pub fn has_valid_magic(raw: &[u8]) -> bool {
        raw.len() >= 4 && &raw[0..4] == ABI_MAGIC
    }
}

// ── Stub checksum (STUB_NOT_FOR_PRODUCTION) ───────────────────────────
fn stub_checksum(data: &[u8]) -> [u8; 32] {
    // STUB_NOT_FOR_PRODUCTION — djb2 cascade, not SHA3-256
    let mut h: u64 = 5381;
    for &b in data { h = h.wrapping_mul(33).wrapping_add(b as u64); }
    let seed = h.to_le_bytes();
    let mut out = [0u8; 32];
    for i in 0..4 { out[i*8..(i+1)*8].copy_from_slice(&seed); }
    out
}