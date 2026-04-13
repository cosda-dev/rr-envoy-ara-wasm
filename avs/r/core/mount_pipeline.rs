// Mount Pipeline (template)

use crate::surface_runtime::RuntimeError;

pub struct MountPipeline;

impl MountPipeline {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, state: String) -> Result<String, RuntimeError> {
        if state.is_empty() {
            return Err(RuntimeError::PipelineError);
        }
        Ok(format!("mounted: {}", state))
    }
}
