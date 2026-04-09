use anyhow::Result;
use serde::Serialize;

use crate::config::Config;

#[derive(Debug, Clone, Serialize)]
pub struct ContractReport {
    pub score: f64,
    pub total: usize,
    pub compliant: usize,
}

pub fn run(cfg: &Config) -> Result<ContractReport> {
    let reports = rr_toolchain_ast::scan_engines(&cfg.path)?;
    let summary = rr_toolchain_ast::summarize(&reports);
    Ok(ContractReport {
        score: summary.compliance,
        total: summary.total,
        compliant: summary.compliant,
    })
}
