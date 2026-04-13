// SRFN Resolver (template)

use std::collections::HashMap;

#[derive(Debug)]
pub enum SrfnError {
    Invalid,
}

pub struct SRFNResolver {
    registry: HashMap<String, String>,
}

impl SRFNResolver {
    pub fn new() -> Self {
        let mut registry = HashMap::new();
        registry.insert("open.editor".into(), "avs.editor.main".into());
        Self { registry }
    }

    pub fn resolve(&self, srfn: &str) -> Result<String, SrfnError> {
        self.registry
            .get(srfn)
            .cloned()
            .ok_or(SrfnError::Invalid)
    }
}
