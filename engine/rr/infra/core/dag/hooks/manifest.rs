#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum HookStage {
    PreProcess,
    Execute,
    PostProcess,
    Validation,
    ErrorHandler,
}

#[derive(Clone, Debug)]
pub struct HookManifest {
    pub id: String,
    pub stage: HookStage,
    pub priority: u32,
    pub deterministic: bool,
}
