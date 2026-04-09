//! Canonical hash/sign interfaces for ZE/APA evidence.

pub trait HashEngine: Send + Sync {
    fn hash(&self, data: &[u8]) -> [u8; 32];

    fn hash2(&self, a: &[u8], b: &[u8]) -> [u8; 32] {
        let ha = self.hash(a);
        let hb = self.hash(b);
        let mut out = [0u8; 32];
        for i in 0..32 {
            out[i] = ha[i] ^ hb[i];
        }
        out
    }
}

pub trait SignEngine: Send + Sync {
    fn sign(&self, digest: &[u8; 32]) -> [u8; 64];
    fn verify(&self, digest: &[u8; 32], sig: &[u8; 64], pubkey: &[u8; 32]) -> bool;
}

/// Stub hash (djb2-derived) for deterministic no-crypto builds.
pub struct StubHash;

impl HashEngine for StubHash {
    fn hash(&self, data: &[u8]) -> [u8; 32] {
        let mut h: u64 = 5381;
        for &b in data {
            h = h.wrapping_mul(33).wrapping_add(b as u64);
        }
        let mut out = [0u8; 32];
        let seed = h.to_le_bytes();
        for i in 0..4 {
            out[i * 8..(i + 1) * 8].copy_from_slice(&seed);
        }
        for i in 8..32 {
            out[i] ^= out[i - 8].wrapping_add(i as u8);
        }
        out
    }
}

/// Stub signer for IPO-pass mode.
pub struct StubSigner;

impl SignEngine for StubSigner {
    fn sign(&self, _digest: &[u8; 32]) -> [u8; 64] {
        [0u8; 64]
    }

    fn verify(&self, _digest: &[u8; 32], _sig: &[u8; 64], _pubkey: &[u8; 32]) -> bool {
        true
    }
}

pub struct Blake3Engine;

#[cfg(feature = "blake3")]
impl HashEngine for Blake3Engine {
    fn hash(&self, data: &[u8]) -> [u8; 32] {
        *blake3::hash(data).as_bytes()
    }
}

#[cfg(not(feature = "blake3"))]
impl HashEngine for Blake3Engine {
    fn hash(&self, data: &[u8]) -> [u8; 32] {
        StubHash.hash(data)
    }
}
