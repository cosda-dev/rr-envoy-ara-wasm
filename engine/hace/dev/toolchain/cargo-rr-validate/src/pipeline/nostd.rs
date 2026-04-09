use anyhow::Result;
use cargo_rr_nostd_ast_audit::{scan_path, summarize, Finding, Summary};
use serde::Serialize;

use crate::config::Config;

#[derive(Debug, Clone, Serialize)]
pub struct NoStdReport {
    pub summary: Summary,
    pub findings: Vec<Finding>,
    pub deterministic_violations: usize,
}

pub fn run(cfg: &Config) -> Result<NoStdReport> {
    let findings = scan_path(&cfg.path)?;
    let findings: Vec<Finding> = findings
        .into_iter()
        .filter(|f| in_rc_scope(&f.file))
        .collect();
    let summary = summarize(&findings, cfg.min_confidence);
    let deterministic_violations = findings
        .iter()
        .filter(|f| f.confidence >= cfg.min_confidence)
        .filter(|f| matches!(f.kind.as_str(), "powf_usage" | "format_macro"))
        .count();
    Ok(NoStdReport {
        summary,
        findings,
        deterministic_violations,
    })
}

fn in_rc_scope(file: &str) -> bool {
    (file.contains("/core/src/") || file.contains("/core/plb/"))
        && !file.contains("/core/src/tests/")
        && !file.contains("/core/src/bin/")
}
