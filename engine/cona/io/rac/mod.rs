use cona_fem_shell::FemShellOrchestrator;

pub const RAC_LAYER: &str = "RACI";
pub const CANON_SCOPE: &str = "instance-local adaptive dispatch";

pub struct RacRouter {
    shell: FemShellOrchestrator,
}

impl Default for RacRouter {
    fn default() -> Self {
        Self::new()
    }
}

impl RacRouter {
    pub fn new() -> Self {
        Self {
            shell: FemShellOrchestrator::new(),
        }
    }

    pub fn dispatch(&self, route: &str, payload: &str) -> Result<String, String> {
        self.shell.execute_route(route, payload.to_string())
    }

    pub fn dispatch_fan(&self, fan: &str, payload: &str) -> Result<String, String> {
        self.shell.execute_fan(fan, payload.to_string())
    }
}
