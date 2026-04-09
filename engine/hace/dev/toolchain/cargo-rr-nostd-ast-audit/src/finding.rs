use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Severity {
    Critical,
    High,
    Medium,
}

#[derive(Clone, Debug, Serialize)]
pub struct Finding {
    pub file: String,
    pub kind: String,
    pub value: String,
    pub severity: Severity,
    pub confidence: f32,
}

impl Finding {
    pub fn critical(file: &str, kind: &str, value: String, confidence: f32) -> Self {
        Self {
            file: file.to_string(),
            kind: kind.to_string(),
            value,
            severity: Severity::Critical,
            confidence,
        }
    }

    pub fn high(file: &str, kind: &str, value: String, confidence: f32) -> Self {
        Self {
            file: file.to_string(),
            kind: kind.to_string(),
            value,
            severity: Severity::High,
            confidence,
        }
    }

    pub fn medium(file: &str, kind: &str, value: String, confidence: f32) -> Self {
        Self {
            file: file.to_string(),
            kind: kind.to_string(),
            value,
            severity: Severity::Medium,
            confidence,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Summary {
    pub total: usize,
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
    pub fail_gate: bool,
}
