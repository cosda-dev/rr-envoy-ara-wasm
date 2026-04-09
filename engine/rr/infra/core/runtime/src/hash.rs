//! Hashing — FEH (Feature Entity Hash) using SHA256.
//! Deterministic, no_std compatible.

/// Compute FEH (SHA256) of raw bytes.
/// Used by emit_apa! and feh!() macros.
pub fn feh_of_bytes(data: &[u8]) -> [u8; 32] {
    // TODO Phase 2: use sha2::Sha256 (no_std compatible with sha2 crate)
    // MVP: simple XOR-fold placeholder to keep no_std compile clean
    let mut out = [0u8; 32];
    for (i, &b) in data.iter().enumerate() {
        out[i % 32] ^= b.wrapping_add(i as u8);
    }
    out
}

/// Compute FEH of a serde-serializable value.
/// Requires: value implements AsRef<[u8]> or is pre-serialized.
pub fn feh_of<T: AsRef<[u8]>>(val: T) -> [u8; 32] {
    feh_of_bytes(val.as_ref())
}
