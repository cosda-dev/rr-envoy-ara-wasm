//! rc/ — RC (Rule Contract) executor + ruleset + DIM builder.

pub mod dim;
pub mod executor;
pub mod ruleset;

pub use dim::{build_dim, fill_delta, DimCore, DimOverlay, DimSnapshot};
pub use executor::{rc_run, RcError, RcFrame, RcResult};
pub use ruleset::Ruleset;
