
use crate::rac::{BridgeDescriptor, RacPolicy};

/// Bridge adapter contract (Phase 1 skeleton).
pub trait BridgeAdapter {
    fn descriptor(&self) -> BridgeDescriptor;

    fn allow(&self, rac: &dyn RacPolicy) -> bool {
        rac.allow_bridge(&self.descriptor())
    }
}