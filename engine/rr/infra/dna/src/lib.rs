#![no_std]
#![doc = "Royal DNA — CRD-Sealed v2.0. Reality Seeds only, no execution."]

pub mod aid;
pub mod agme;
pub mod authority;
pub mod execute_plane;
pub mod master_trait;
pub mod metering;
pub mod traits;
pub mod transaction;

pub use aid::Aid;
pub use agme::{
    canonical_ime_spec, validate_ime_claim, AgmeImeViolation, ImeCode, ImeDomain, ImeExecutionClaim,
    ImeSpec, SealCeiling, AGME_IME_INVARIANTS, IME_CATALOG,
};
pub use authority::AuthorityLevel;
pub use execute_plane::{
    canonical_hookpoint, ApeHookpoint, ApeOrchestrator, ExecuteOwner, FemHookpoint, FemSurface,
    HookAuthorityClass, HookpointId, HookpointSpec, MeController, MeHookpoint, NepKind,
    NepManifest, APE_HOOKPOINTS, FEM_HOOKPOINTS, ME_HOOKPOINTS,
};
pub use master_trait::{
    AstcProfile, DnaError, HookPoint, IoSchema, IpoDescriptor, Output, Payload, PegDescriptor,
    RoyalPartnerDNA,
};
pub use metering::MeteringUnit;
pub use transaction::TransactionId;
