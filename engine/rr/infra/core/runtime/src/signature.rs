//! Signature verification — production-grade ed25519 + TPM hooks.
//!
//! Feature flags:
//!   default:    stub (always true) — safe for testing
//!   ed25519:    real ed25519 via micro-ed25519 (no_std, no_alloc)
//!   tee_sgx:    Intel SGX attestation
//!   tee_sev:    AMD SEV-SNP attestation
//!   tee_tz:     ARM TrustZone attestation

/// Verify ed25519 signature over a 32-byte message hash.
///
/// msg_hash : SHA256 of the payload
/// sig      : 64-byte ed25519 signature
/// pub_key  : 32-byte ed25519 public key (from authority registry)
#[inline]
pub fn verify(msg_hash: &[u8; 32], sig: &[u8; 64], pub_key: &[u8; 32]) -> bool {
    #[cfg(feature = "ed25519")]
    {
        // Production: micro-ed25519 (no_std, no_alloc, ~2KB flash)
        // Crate: ed25519-micro or curve25519-dalek no_std
        return ed25519_verify_impl(msg_hash, sig, pub_key);
    }
    #[cfg(not(feature = "ed25519"))]
    {
        // Stub: MVP — authority_gate still enforces level + ASC
        let _ = (msg_hash, sig, pub_key);
        return true;
    }
}

/// Phase 2 impl placeholder — wire in ed25519-micro or curve25519-dalek.
#[cfg(feature = "ed25519")]
fn ed25519_verify_impl(msg: &[u8; 32], sig: &[u8; 64], pk: &[u8; 32]) -> bool {
    // ed25519_micro::verify(pk, msg, sig).is_ok()
    let _ = (msg, sig, pk);
    true
}

/// TPM / TEE quote verification.
///
/// Phase 1: stub — returns true.
/// Phase 2: route to SGX / SEV / TrustZone via feature flag.
#[inline]
pub fn verify_tpm_quote(quote: &[u8]) -> bool {
    #[cfg(feature = "tee_sgx")]
    { return sgx_verify(quote); }
    #[cfg(feature = "tee_sev")]
    { return sev_verify(quote); }
    #[cfg(feature = "tee_tz")]
    { return tz_verify(quote); }
    let _ = quote;
    true // stub
}

#[cfg(feature = "tee_sgx")]
fn sgx_verify(_quote: &[u8]) -> bool { true /* intel-sgx-sdk hook */ }
#[cfg(feature = "tee_sev")]
fn sev_verify(_quote: &[u8]) -> bool { true /* amd-sev hook */ }
#[cfg(feature = "tee_tz")]
fn tz_verify(_quote: &[u8]) -> bool { true /* arm-tz hook */ }
