use anyhow::{Context, Result};
use serde::Serialize;
use std::process::Command;

use crate::config::Config;

#[derive(Debug, Clone, Serialize)]
pub struct AutoFixResult {
    pub changed: bool,
    pub changed_files: usize,
}

pub fn run(cfg: &Config) -> Result<AutoFixResult> {
    let mut changed_files = 0usize;

    // Prefer direct binary if available.
    let direct = Command::new("cargo-rr-fix")
        .arg("--path")
        .arg(&cfg.path)
        .arg("--apply")
        .output();

    let output = match direct {
        Ok(out) => out,
        Err(_) => Command::new("cargo")
            .arg("run")
            .arg("-q")
            .arg("-p")
            .arg("cargo-rr-fix")
            .arg("--")
            .arg("--path")
            .arg(&cfg.path)
            .arg("--apply")
            .output()
            .context("failed to run cargo-rr-fix via cargo run")?,
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix("rr-fix summary: touched=") {
            let num = rest.split(',').next().unwrap_or("0");
            changed_files = num.parse::<usize>().unwrap_or(0);
            break;
        }
    }

    Ok(AutoFixResult {
        changed: changed_files > 0,
        changed_files,
    })
}
