use anyhow::{Context, Result};
use serde::Serialize;
use serde_yaml::Value;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::config::Config;

#[derive(Debug, Clone, Serialize)]
pub struct ManifestReport {
    pub manifests_scanned: usize,
    pub canon_paths_total: usize,
    pub unresolved_paths: usize,
    pub missing: Vec<String>,
}

pub fn run(cfg: &Config) -> Result<ManifestReport> {
    let mut manifests_scanned = 0usize;
    let mut canon_paths_total = 0usize;
    let mut missing = Vec::new();

    for entry in WalkDir::new(&cfg.path) {
        let entry = entry?;
        let path = entry.path();
        if path.file_name().and_then(|s| s.to_str()) != Some("manifest.ail") {
            continue;
        }
        manifests_scanned += 1;

        let content = fs::read_to_string(path)
            .with_context(|| format!("failed reading {}", path.display()))?;
        let yaml = extract_yaml_block(&content);
        let doc: Value = serde_yaml::from_str(&yaml).unwrap_or(Value::Null);
        let Some(map) = doc.get("canon_files").and_then(|v| v.as_mapping()) else {
            continue;
        };

        for (_key, value) in map {
            let Some(raw_path) = value.as_str() else {
                continue;
            };
            canon_paths_total += 1;
            let resolved = resolve_manifest_path(path, raw_path);
            if !resolved.exists() {
                missing.push(format!(
                    "{} => {}",
                    path.display(),
                    raw_path
                ));
            }
        }
    }

    Ok(ManifestReport {
        manifests_scanned,
        canon_paths_total,
        unresolved_paths: missing.len(),
        missing,
    })
}

fn extract_yaml_block(content: &str) -> String {
    let mut in_yaml = false;
    let mut lines = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if !in_yaml {
            if trimmed.starts_with("```yaml") {
                in_yaml = true;
            }
            continue;
        }
        if trimmed.starts_with("```") {
            break;
        }
        lines.push(line);
    }
    if lines.is_empty() {
        content.to_string()
    } else {
        lines.join("\n")
    }
}

fn resolve_manifest_path(manifest_path: &Path, raw: &str) -> PathBuf {
    if let Some(rest) = raw.strip_prefix("ha:/e/") {
        return PathBuf::from("engine").join(rest);
    }
    if raw.starts_with("engine/") {
        return PathBuf::from(raw);
    }
    manifest_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(raw)
}
