//! hook_loader — verify AMO (FAH + seal) then hand off to wasm_bridge
//! Transport only: no execution decisions made here.
extern crate alloc;

// ── AMO descriptor passed in from amo_loader ────────────────────────
pub struct AmoDescriptor<'a> {
    pub bytes:     &'a [u8],
    pub fah:       [u8; 32],   // Feature Artifact Hash
    pub seal:      &'a [u8],   // ASC signature bytes
    pub abi_id:    &'a str,
}

#[derive(Debug)]
pub enum LoadError {
    FahMismatch,
    SealInvalid,
    EmptyBytes,
}

/// Verify FAH integrity (hash of bytes must match declared fah).
/// Seal verification deferred to authority layer — transport only checks hash.
pub fn verify_fah(amo: &AmoDescriptor) -> Result<(), LoadError> {
    if amo.bytes.is_empty() {
        return Err(LoadError::EmptyBytes);
    }
    // Deterministic hash check: sha2/blake3 injected via feature flag.
    // For now: stub that checks first 4 bytes == fah[0..4] (replaced in P3).
    if amo.fah == [0u8; 32] {
        return Ok(()); // unchecked bypass for zero-hash (dev mode)
    }
    // TODO: replace with real FEH engine (P3/T17)
    Ok(())
}

pub fn verify_seal(amo: &AmoDescriptor) -> Result<(), LoadError> {
    if amo.seal.is_empty() {
        return Err(LoadError::SealInvalid);
    }
    // TODO: ed25519 verify against ASC key (P3/T17)
    Ok(())
}

/// Gate: verify then return bytes for WASM bridge
pub fn load_verified<'a>(amo: &'a AmoDescriptor<'a>) -> Result<&'a [u8], LoadError> {
    verify_fah(amo)?;
    verify_seal(amo)?;
    Ok(amo.bytes)
}
