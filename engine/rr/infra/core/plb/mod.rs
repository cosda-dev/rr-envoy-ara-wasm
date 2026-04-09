//! PLB (Poly Ledger Block) core logic - RR layer (logic only).

pub mod block;
pub mod chain;
pub mod fork;
pub mod merkle;
pub mod sync;
pub mod traits;
pub mod validator;
pub mod verifier;

pub use block::PlbBlock;
pub use chain::PolyLedger;
pub use fork::{ForkDetector, ForkPoint};
pub use validator::ChainValidator;
