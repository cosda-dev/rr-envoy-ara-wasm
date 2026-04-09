//! registry/ — T47/T48/T49: Global Hook Registry persistence layer
//! SDM flatbase backend → global-hook-registry.sdb
pub mod hook_manifest;
pub mod global_hook_registry;

pub use hook_manifest::{HookManifestEntry, HookTypeTag as ManifestHookType, SealStatus};
pub use global_hook_registry::{GlobalHookRegistry, RegistryError, REGISTRY_PATH};
