// State Graph (template)

#[derive(Debug)]
pub enum StateError {
    Invalid,
}

pub struct StateGraph;

impl StateGraph {
    pub fn new() -> Self {
        Self
    }

    pub fn transition(&self, srfn: &str) -> Result<String, StateError> {
        if srfn.is_empty() {
            return Err(StateError::Invalid);
        }
        Ok(format!("state::{}", srfn))
    }
}
