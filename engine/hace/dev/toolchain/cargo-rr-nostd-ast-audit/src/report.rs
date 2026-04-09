use crate::finding::{Finding, Severity, Summary};

pub fn summarize(findings: &[Finding], min_confidence: f32) -> Summary {
    let mut critical = 0usize;
    let mut high = 0usize;
    let mut medium = 0usize;

    for f in findings {
        match f.severity {
            Severity::Critical => critical += 1,
            Severity::High => high += 1,
            Severity::Medium => medium += 1,
        }
    }

    let fail_gate = findings
        .iter()
        .any(|f| matches!(f.severity, Severity::Critical) && f.confidence >= min_confidence);

    Summary {
        total: findings.len(),
        critical,
        high,
        medium,
        fail_gate,
    }
}

pub fn print_human(findings: &[Finding], summary: &Summary) {
    println!("=== NO_STD AST AUDIT ===");
    for f in findings {
        println!(
            "[{:?}][{:.2}] {} :: {} :: {}",
            f.severity, f.confidence, f.file, f.kind, f.value
        );
    }
    println!("--- Summary ---");
    println!("Total: {}", summary.total);
    println!("Critical: {}", summary.critical);
    println!("High: {}", summary.high);
    println!("Medium: {}", summary.medium);
    println!("Fail gate: {}", summary.fail_gate);
}
