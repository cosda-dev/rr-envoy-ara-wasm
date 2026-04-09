//! evidence — canonical evidence stack for rr-infra-core.

pub mod apa_emitter;
pub mod apa_signature;
pub mod astc;
pub mod hash;
pub mod ring;
pub mod trace;

pub use apa_emitter::{mint_and_emit, ApaBundle, PlAnchor};
pub use apa_signature::{sign, verify};
pub use astc::{validate_astc, Astc, AstcRequired, AstcResult};
pub use hash::{Blake3Engine, HashEngine, SignEngine, StubHash, StubSigner};
pub use ring::{flush_batch, push_apa_entry, push_violation};
pub use trace::{ApaOutcome, ApaRecord, ApaRing, ZeProof, ZeStep};
