use crate::rac::{McpDescriptor, RacMode, RacPolicy};

pub trait StorageAdapter {
    fn rac_mode(&self) -> RacMode {
        RacMode::Local
    }

    fn allow_mcp(&self, rac: &dyn RacPolicy, mcp: &McpDescriptor) -> bool {
        rac.allow_mcp(mcp)
    }
}
