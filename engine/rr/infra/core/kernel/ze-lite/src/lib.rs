#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod hash;
mod mmr;
mod proof;
mod signature;
mod ed25519;

pub use hash::{all_zero, DeterministicHashEngine, Hash32, HashEngine};
pub use mmr::{MMRLinker, RollingMmrLinker};
pub use proof::{ProofBuilder, ProofInput, ProofVerifier, ZELiteProof, ZELiteProofEngine};
pub use signature::{LenientSignatureEngine, SignatureEngine, StaticKeySignatureEngine};
pub use ed25519::Ed25519Batch;
