// AVS Runtime Core (template)
// Note: Production entrypoint is AVSE. This module is ARS core logic.

use crate::srfn_resolver::SRFNResolver;
use crate::state_graph::StateGraph;
use crate::mount_pipeline::MountPipeline;
use crate::validator::Validator;

#[derive(Debug, Clone)]
pub enum ArsModality {
    DirectSrfn,
    IntentText,
}

#[derive(Debug, Clone)]
pub struct SurfaceIntent {
    pub srfn: String,
    pub actor: String,
    pub locale: String,
    pub modality: ArsModality,
}

#[derive(Debug, Clone)]
pub struct SurfaceResult {
    pub mounted: String,
    pub evidence_id: Option<String>,
}

#[derive(Debug)]
pub enum RuntimeError {
    InvalidSrfn,
    AuthorityDenied,
    PipelineError,
}

pub struct SurfaceRuntime {
    srfn_resolver: SRFNResolver,
    state_graph: StateGraph,
    mount_pipeline: MountPipeline,
}

impl SurfaceRuntime {
    pub fn new() -> Self {
        Self {
            srfn_resolver: SRFNResolver::new(),
            state_graph: StateGraph::new(),
            mount_pipeline: MountPipeline::new(),
        }
    }

    pub fn handle_intent(&self, intent: SurfaceIntent) -> Result<SurfaceResult, RuntimeError> {
        Validator::validate_srfn(&intent.srfn).map_err(|_| RuntimeError::InvalidSrfn)?;

        let resolved = self.srfn_resolver.resolve(&intent.srfn)?;
        let state = self.state_graph.transition(&resolved)?;
        let mounted = self.mount_pipeline.execute(state)?;

        Ok(SurfaceResult {
            mounted,
            evidence_id: None,
        })
    }
}
