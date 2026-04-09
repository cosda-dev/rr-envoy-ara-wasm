//! authority.rs — AuthorityLevel (D05 fix: expanded to L0..L5)
//! Maps to GAKES v2 hook authority tiers and HRH access control.
//!
//! L0_rr  = ROYDA sovereign (Rust ONLY hooks: Ahook, ArHook, Xhook)
//! L1     = HACE platform   (no WASM, deterministic)
//! L2     = Big-tech certified partner
//! L3     = Standard partner (WASM sandbox)
//! L4     = Extension / viber (sandboxed, deferred)
//! L5     = Consumer surface (UI only, no abort)
//!
//! Aligns with:
//!   - hookpoint-contract.ail §owner_level
//!   - GAKES v2 hook type runtime matrix
//!   - HrhManager authority gate

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AuthorityLevel {
    L0Rr = 0,      // ROYDA sovereign — Rust ONLY (Ahook, ArHook, Xhook)
    L1Hace = 1,    // HACE platform   — no WASM, deterministic
    L2Bigtech = 2, // Big-tech certified partner
    L3Partner = 3, // Standard partner (WASM sandbox allowed)
    L4Ext = 4,     // Extension/viber (sandboxed, deferred priority)
    L5Viber = 5,   // Consumer surface (UI only, no abort capability)
}

impl AuthorityLevel {
    /// True if this level can execute Rust-ONLY hooks (Ahook, ArHook, Xhook).
    #[inline]
    pub fn can_execute_rust_only(self) -> bool {
        matches!(self, Self::L0Rr | Self::L1Hace)
    }

    /// True if this level requires WASM sandbox (cannot run native).
    #[inline]
    pub fn requires_sandbox(self) -> bool {
        matches!(self, Self::L3Partner | Self::L4Ext | Self::L5Viber)
    }

    /// Minimum authority to run Ghook (governance hooks).
    pub const GHOOK_MIN: Self = Self::L2Bigtech;

    /// Minimum authority to run Ahook (authority hooks — Rust ONLY).
    pub const AHOOK_MIN: Self = Self::L0Rr;

    /// Minimum authority to run Shook (surface hooks).
    pub const SHOOK_MIN: Self = Self::L3Partner;

    /// Parse from u8 tag.
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::L0Rr),
            1 => Some(Self::L1Hace),
            2 => Some(Self::L2Bigtech),
            3 => Some(Self::L3Partner),
            4 => Some(Self::L4Ext),
            5 => Some(Self::L5Viber),
            _ => None,
        }
    }
}

// Backward compat aliases (keep partner_example.rs compiling)
pub use AuthorityLevel::L0Rr as Root;
pub use AuthorityLevel::L1Hace as Strategy;
pub use AuthorityLevel::L3Partner as Partner;
