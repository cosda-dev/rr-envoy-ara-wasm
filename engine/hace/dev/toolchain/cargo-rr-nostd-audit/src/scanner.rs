use crate::rules::{rules, Severity};
use anyhow::Result;
use std::fs;
use walkdir::WalkDir;

#[derive(Debug)]
pub struct Finding {
    pub file: String,
    pub line: usize,
    pub rule: String,
    pub severity: Severity,
    pub snippet: String,
}

#[derive(Debug)]
pub struct Summary {
    pub total: usize,
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
}

pub fn scan_workspace(root: &str) -> Result<Vec<Finding>> {
    let mut findings = Vec::new();
    let ruleset = rules();

    for entry in WalkDir::new(root) {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }
        let content = fs::read_to_string(path)?;
        for (line_no, line) in content.lines().enumerate() {
            for rule in &ruleset {
                if rule.pattern.is_match(line) {
                    findings.push(Finding {
                        file: path.display().to_string(),
                        line: line_no + 1,
                        rule: rule.name.to_string(),
                        severity: rule.severity,
                        snippet: line.trim().to_string(),
                    });
                }
            }
        }
    }

    Ok(findings)
}

pub fn summarize(findings: &[Finding]) -> Summary {
    let mut summary = Summary {
        total: findings.len(),
        critical: 0,
        high: 0,
        medium: 0,
    };
    for f in findings {
        match f.severity {
            Severity::Critical => summary.critical += 1,
            Severity::High => summary.high += 1,
            Severity::Medium => summary.medium += 1,
        }
    }
    summary
}
