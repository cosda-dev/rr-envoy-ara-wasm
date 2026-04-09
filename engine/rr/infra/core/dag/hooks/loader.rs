use super::{HookManifest, HookRegistry, HookStage};

pub fn load_manifest(registry: &mut HookRegistry, manifest: HookManifest, hook_fn: fn(&str)) {
    let stage = match manifest.stage {
        HookStage::PreProcess => HookStage::PreProcess,
        HookStage::Execute => HookStage::Execute,
        HookStage::PostProcess => HookStage::PostProcess,
        HookStage::Validation => HookStage::Validation,
        HookStage::ErrorHandler => HookStage::ErrorHandler,
    };

    registry.register(stage, manifest.priority, hook_fn);
}
