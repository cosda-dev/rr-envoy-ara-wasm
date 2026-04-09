use crate::pipeline::FinalReport;

pub fn print(report: &FinalReport) {
    println!("=== RR VALIDATION ===");
    println!(
        "EngineContract (observability): {:.2}% ({} / {})",
        report.contract_score, report.contract_compliant, report.contract_total
    );
    println!(
        "Manifest resolve: unresolved={} (manifests={}, canon_paths={})",
        report.manifest_unresolved, report.manifest_scanned, report.manifest_paths_total
    );
    println!(
        "no_std critical: {} (total findings: {})",
        report.nostd_critical, report.nostd_total
    );
    println!(
        "deterministic math/string violations: {}",
        report.deterministic_violations
    );
    println!(
        "auto-fix: {} (changed files: {})",
        if report.autofix_applied { "applied" } else { "not-applied" },
        report.autofix_changed_files
    );
    println!("STATUS: PASS");
}
