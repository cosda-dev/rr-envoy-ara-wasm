use crate::error::GovernanceError;
use serde_json::Value;

#[derive(Clone, Debug, Default)]
pub struct RealmCoordinator;

impl RealmCoordinator {
    pub fn new() -> Self {
        Self
    }

    pub async fn coordinate(
        &self,
        realms: &[&str],
        _allocations: &Value,
    ) -> Result<Vec<String>, GovernanceError> {
        let mut out = Vec::new();
        for r in realms {
            out.push((*r).to_string());
        }
        Ok(out)
    }

    pub async fn get_status(&self) -> Result<Value, GovernanceError> {
        Ok(serde_json::json!({
            "status": "ok",
            "realms_active": 0
        }))
    }
}
