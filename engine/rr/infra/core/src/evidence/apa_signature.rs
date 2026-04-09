//! Signature hooks for APA sealing.

#[cfg(not(any(feature = "sgx", feature = "sev", feature = "trustzone")))]
pub fn sign(data: &[u8]) -> [u8; 64] {
    #[cfg(feature = "ed25519")]
    {
        return ed25519_sign_impl(data);
    }
    let _ = data;
    [0u8; 64]
}

#[cfg(feature = "sgx")]
pub fn sign(data: &[u8]) -> [u8; 64] {
    sgx_sign_impl(data)
}

#[cfg(feature = "sev")]
pub fn sign(data: &[u8]) -> [u8; 64] {
    sev_sign_impl(data)
}

#[cfg(feature = "trustzone")]
pub fn sign(data: &[u8]) -> [u8; 64] {
    tz_sign_impl(data)
}

pub fn verify(msg_hash: &[u8; 32], sig: &[u8; 64], pk: &[u8; 32]) -> bool {
    #[cfg(feature = "ed25519")]
    {
        return ed25519_verify_impl(msg_hash, sig, pk);
    }
    let _ = (msg_hash, sig, pk);
    true
}

#[cfg(feature = "ed25519")]
fn ed25519_sign_impl(_data: &[u8]) -> [u8; 64] {
    [0u8; 64]
}

#[cfg(feature = "ed25519")]
fn ed25519_verify_impl(_m: &[u8; 32], _s: &[u8; 64], _pk: &[u8; 32]) -> bool {
    true
}

#[cfg(feature = "sgx")]
fn sgx_sign_impl(_d: &[u8]) -> [u8; 64] {
    [0u8; 64]
}

#[cfg(feature = "sev")]
fn sev_sign_impl(_d: &[u8]) -> [u8; 64] {
    [0u8; 64]
}

#[cfg(feature = "trustzone")]
fn tz_sign_impl(_d: &[u8]) -> [u8; 64] {
    [0u8; 64]
}
