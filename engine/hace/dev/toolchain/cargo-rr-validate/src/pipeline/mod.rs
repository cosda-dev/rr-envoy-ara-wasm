pub mod autofix;
pub mod contract;
pub mod manifest;
pub mod nostd;

use anyhow::{bail, Result};
use serde::Serialize;

use crate::config::Config;

#[derive(Debug, Clone, Serialize)]
pub struct FinalReport {
    pub contract_score: f64,
    pub contract_total: usize,
    pub contract_compliant: usize,
    pub manifest_scanned: usize,
    pub manifest_paths_total: usize,
    pub manifest_unresolved: usize,
    pub nostd_total: usize,
    pub nostd_critical: usize,
    pub deterministic_violations: usize,
    pub autofix_applied: bool,
    pub autofix_changed_files: usize,
}

pub fn run_pipeline(cfg: &Config) -> Result<FinalReport> {
    let contract = contract::run(cfg)?;

    if cfg.fail_fast && cfg.strict && cfg.enforce_contract && contract.score < cfg.contract_threshold {
        bail!(
            "EngineContract compliance too low: {:.2}% < {:.2}%",
            contract.score,
            cfg.contract_threshold
        );
    }

    let manifest = manifest::run(cfg)?;
    if cfg.fail_fast && cfg.strict && manifest.unresolved_paths > 0 {
        bail!("manifest resolve failed: {} missing canon paths", manifest.unresolved_paths);
    }
    if cfg.fail_fast && cfg.strict && manifest.manifests_scanned == 0 {
        bail!("manifest gate failed: no manifest.ail found in scope");
    }

    let mut nostd = nostd::run(cfg)?;
    let mut autofix_applied = false;
    let mut autofix_changed_files = 0usize;

    if cfg.autofix_enabled {
        for _ in 0..cfg.max_fix_iter {
            if nostd.summary.critical == 0 {
                break;
            }
            let fix = autofix::run(cfg)?;
            if !fix.changed {
                break;
            }
            autofix_applied = true;
            autofix_changed_files += fix.changed_files;
            nostd = nostd::run(cfg)?;
        }
    }

    let report = FinalReport {
        contract_score: contract.score,
        contract_total: contract.total,
        contract_compliant: contract.compliant,
        manifest_scanned: manifest.manifests_scanned,
        manifest_paths_total: manifest.canon_paths_total,
        manifest_unresolved: manifest.unresolved_paths,
        nostd_total: nostd.summary.total,
        nostd_critical: nostd.summary.critical,
        deterministic_violations: nostd.deterministic_violations,
        autofix_applied,
        autofix_changed_files,
    };

    enforce(&report, cfg)?;
    Ok(report)
}

fn enforce(r: &FinalReport, cfg: &Config) -> Result<()> {
    if cfg.enforce_contract && r.contract_score < cfg.contract_threshold {
        bail!(
            "EngineContract compliance too low: {:.2}% < {:.2}%",
            r.contract_score,
            cfg.contract_threshold
        );
    }
    if r.manifest_unresolved > 0 {
        bail!("manifest resolve failed: {} missing canon paths", r.manifest_unresolved);
    }
    if cfg.strict && r.manifest_scanned == 0 {
        bail!("manifest gate failed: no manifest.ail found in scope");
    }
    if r.deterministic_violations > 0 {
        bail!(
            "deterministic math/string violations found: {}",
            r.deterministic_violations
        );
    }
    Ok(())
}
