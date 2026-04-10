use crate::error::FanError;

/// Canonical runtime targets supported by FAN V2.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RuntimeTarget {
    Rust,
    Python,
    Wasm,
    Dart,
}

impl RuntimeTarget {
    pub const fn as_str(&self) -> &'static str {
        match self {
            RuntimeTarget::Rust => "rust",
            RuntimeTarget::Python => "python",
            RuntimeTarget::Wasm => "wasm",
            RuntimeTarget::Dart => "dart",
        }
    }
}

/// Execution location strategy for local/cloud deployments.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExecutionMode {
    Local,
    Cloud,
    Hybrid,
}

/// Hybrid runtime binding for a FAN entry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ExecutionRoute<'a> {
    pub local_rrp: &'a str,
    pub cloud_rrp: Option<&'a str>,
    pub mode: ExecutionMode,
}

impl<'a> ExecutionRoute<'a> {
    pub const fn local(local_rrp: &'a str) -> Self {
        Self {
            local_rrp,
            cloud_rrp: None,
            mode: ExecutionMode::Local,
        }
    }

    pub const fn hybrid(local_rrp: &'a str, cloud_rrp: &'a str) -> Self {
        Self {
            local_rrp,
            cloud_rrp: Some(cloud_rrp),
            mode: ExecutionMode::Hybrid,
        }
    }

    pub const fn cloud(cloud_rrp: &'a str, local_fallback: &'a str) -> Self {
        Self {
            local_rrp: local_fallback,
            cloud_rrp: Some(cloud_rrp),
            mode: ExecutionMode::Cloud,
        }
    }

    pub fn select(&self, prefer_cloud: bool) -> Result<&'a str, FanError> {
        match self.mode {
            ExecutionMode::Local => Ok(self.local_rrp),
            ExecutionMode::Cloud => self.cloud_rrp.ok_or(FanError::RouteUnavailable),
            ExecutionMode::Hybrid => {
                if prefer_cloud {
                    Ok(self.cloud_rrp.unwrap_or(self.local_rrp))
                } else {
                    Ok(self.local_rrp)
                }
            }
        }
    }
}
