//! Comet IO — semantic duality layer (input/output, source/target, caller/callee).

#![forbid(unsafe_code)]

pub mod ara;
pub mod canon;
pub mod dim;
pub mod envelope;
pub mod intent;
pub mod model;
pub mod peg;

pub use ara::AraContext;
pub use canon::{CANON_SCOPE as RACEX_CANON_SCOPE, RAC_LAYER as RACEX_LAYER};
pub use dim::DimContext;
pub use envelope::{AuthorityEnvelope, IoEnvelope};
pub use intent::{
    AuthorityContext, BoundIntent, CometIngressPort, CometReply, ExternalIntent, IngressError,
    IngressErrorKind, IngressProtocol,
};
pub use model::{CometIo, StreamClassHint};
pub use peg::quic::{QuicAdapter, QuicIngressFrame};
