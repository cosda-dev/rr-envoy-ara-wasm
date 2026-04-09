//! hook_manifest.rs — T47: HookManifestEntry schema (canonical)
//! Flatbase record: key = hook_id (8 bytes LE), value = encoded manifest.
//!
//! This is the "Sổ hộ khẩu" — identity record for every Hook in the Alliance.
//! Stored in global-hook-registry.sdb via SDM flatbase.
//!
//! FIX: encode/decode uses naive byte layout (not CBOR yet).
//! ERA5: Replace with CBOR canonical encoding in P5/T18.
extern crate alloc;

// ── HookType byte tag (canonical — mirrors hrh::types::HookType) ─────
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookTypeTag {
    Ghook  = 0,
    Ahook  = 1,
    Xhook  = 2,
    Khook  = 3,
    Hook   = 4,
    Ehook  = 5,
    Shook  = 6,
    RcHook = 7,
    ArHook = 8,
}

impl HookTypeTag {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Ghook),  1 => Some(Self::Ahook),
            2 => Some(Self::Xhook),  3 => Some(Self::Khook),
            4 => Some(Self::Hook),   5 => Some(Self::Ehook),
            6 => Some(Self::Shook),  7 => Some(Self::RcHook),
            8 => Some(Self::ArHook), _ => None,
        }
    }
}

// ── SealStatus ───────────────────────────────────────────────────────
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SealStatus {
    Unsigned  = 0, // not yet approved
    Sealed    = 1, // Alliance-signed, production ready
    Revoked   = 2, // revoked — must not load
    TestOnly  = 3, // STUB_NOT_FOR_PRODUCTION
}

// ── HookManifestEntry ────────────────────────────────────────────────
/// CGE schema T47: Meta-Authority record for one Hook.
/// Stored as: key=hook_id(u64 LE), value=encoded HookManifestEntry.
#[derive(Debug, Clone)]
pub struct HookManifestEntry {
    pub hook_id:           u64,         // Primary Key
    pub hook_type:         HookTypeTag,
    pub priority:          u8,          // 0=CRITICAL, 1=STANDARD, 2=DEFERRED
    pub weight:            u16,
    pub fah_hash:          [u8; 32],    // Feature Artifact Hash (BLAKE3 in P5)
    pub provider_identity: [u8; 32],    // Actor/Org hash (not string — no_std)
    pub seal_status:       SealStatus,
    pub load_path_len:     u8,          // max 255 chars
    pub load_path:         [u8; 255],   // UTF-8 path to .wasm/.so, zero-padded
}

impl HookManifestEntry {
    /// Fixed encoded size = 8+1+1+2+32+32+1+1+255 = 333 bytes
    pub const ENCODED_LEN: usize = 333;

    pub fn key_bytes(hook_id: u64) -> [u8; 8] {
        hook_id.to_le_bytes()
    }

    /// Encode to fixed 333-byte buffer.
    pub fn encode(&self) -> [u8; Self::ENCODED_LEN] {
        let mut buf = [0u8; Self::ENCODED_LEN];
        let mut pos = 0usize;

        buf[pos..pos+8].copy_from_slice(&self.hook_id.to_le_bytes()); pos += 8;
        buf[pos] = self.hook_type as u8; pos += 1;
        buf[pos] = self.priority;        pos += 1;
        buf[pos..pos+2].copy_from_slice(&self.weight.to_le_bytes()); pos += 2;
        buf[pos..pos+32].copy_from_slice(&self.fah_hash); pos += 32;
        buf[pos..pos+32].copy_from_slice(&self.provider_identity); pos += 32;
        buf[pos] = self.seal_status as u8; pos += 1;
        buf[pos] = self.load_path_len;     pos += 1;
        buf[pos..pos+255].copy_from_slice(&self.load_path);

        buf
    }

    /// Decode from 333-byte buffer.
    pub fn decode(buf: &[u8]) -> Option<Self> {
        if buf.len() < Self::ENCODED_LEN { return None; }
        let mut pos = 0usize;

        let hook_id = u64::from_le_bytes(buf[pos..pos+8].try_into().ok()?); pos += 8;
        let hook_type = HookTypeTag::from_u8(buf[pos])?; pos += 1;
        let priority = buf[pos]; pos += 1;
        let weight = u16::from_le_bytes(buf[pos..pos+2].try_into().ok()?); pos += 2;
        let mut fah_hash = [0u8; 32];
        fah_hash.copy_from_slice(&buf[pos..pos+32]); pos += 32;
        let mut provider_identity = [0u8; 32];
        provider_identity.copy_from_slice(&buf[pos..pos+32]); pos += 32;
        let seal_status = match buf[pos] {
            0 => SealStatus::Unsigned, 1 => SealStatus::Sealed,
            2 => SealStatus::Revoked,  3 => SealStatus::TestOnly,
            _ => return None,
        }; pos += 1;
        let load_path_len = buf[pos]; pos += 1;
        let mut load_path = [0u8; 255];
        load_path.copy_from_slice(&buf[pos..pos+255]);

        Some(Self {
            hook_id, hook_type, priority, weight,
            fah_hash, provider_identity, seal_status,
            load_path_len, load_path,
        })
    }

    /// Build a test/stub entry (SealStatus::TestOnly).
    pub fn stub(hook_id: u64, hook_type: HookTypeTag, load_path: &str) -> Self {
        let mut path_buf = [0u8; 255];
        let path_bytes = load_path.as_bytes();
        let len = path_bytes.len().min(255);
        path_buf[..len].copy_from_slice(&path_bytes[..len]);

        Self {
            hook_id,
            hook_type,
            priority:          1,
            weight:            100,
            fah_hash:          [0u8; 32], // FIX: fill with real BLAKE3 in P5
            provider_identity: [0u8; 32], // FIX: fill with actor hash in P5
            seal_status:       SealStatus::TestOnly,
            load_path_len:     len as u8,
            load_path:         path_buf,
        }
    }
}
