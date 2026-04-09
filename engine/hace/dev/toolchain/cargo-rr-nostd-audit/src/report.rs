use crate::rules::Severity;
use crate::scanner::{Finding, Summary};
use colored::Colorize;

pub fn print(findings: &[Finding], summary: &Summary) {
    println!("\n=== NO_STD AUDIT ===");
    for f in findings {
        let sev = match f.severity {
            Severity::Critical => "CRITICAL".red().bold(),
            Severity::High => "HIGH".yellow().bold(),
            Severity::Medium => "MEDIUM".blue().bold(),
        };
        println!(
            "[{}][{}] {}:{} => {}",
            sev,
            f.rule,
            f.file,
            f.line,
            f.snippet
        );
    }

    println!("\n--- Summary ---");
    println!("Total: {}", summary.total);
    println!("Critical: {}", summary.critical);
    println!("High: {}", summary.high);
    println!("Medium: {}", summary.medium);
}
