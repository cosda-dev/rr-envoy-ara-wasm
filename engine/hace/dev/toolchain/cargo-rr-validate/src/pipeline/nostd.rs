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
    let path_str = cfg.path.to_string_lossy();
    let acm_mode = path_str.contains("/acm") || path_str.ends_with("acm");

    let findings: Vec<Finding> = findings
        .into_iter()
        .filter(|f| in_scope(&f.file, acm_mode))
        .collect();
    let summary = summarize(&findings, cfg.min_confidence);
    let deterministic_violations = findings
        .iter()
        .filter(|f| f.confidence >= cfg.min_confidence)
        .filter(|f| {
            if acm_mode {
                matches!(
                    f.kind.as_str(),
                    "powf_usage"
                        | "format_macro"
                        | "random_usage"
                        | "rand_alias_usage"
                        | "nondeterministic_time"
                )
            } else {
                matches!(f.kind.as_str(), "powf_usage" | "format_macro")
            }
        })
        .count();
    Ok(NoStdReport {
        summary,
        findings,
        deterministic_violations,
    })
}

fn in_scope(file: &str, acm_mode: bool) -> bool {
    if acm_mode {
        return file.contains("/acm/src/") && !file.contains("/acm/src/tests/");
    }
    (file.contains("/core/src/") || file.contains("/core/plb/"))
        && !file.contains("/core/src/tests/")
        && !file.contains("/core/src/bin/")
}
