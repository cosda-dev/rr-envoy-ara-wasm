use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

const TEMPLATE_DIM: &str = "pub fn dim_hash() -> [u8; 32] { [0u8; 32] }\n";
const TEMPLATE_RULESET: &str = "pub fn ruleset_hash() -> [u8; 32] { [0u8; 32] }\n";
const TEMPLATE_ZE: &str = "pub fn generate_ze() -> [u8; 32] { [0u8; 32] }\n";
const TEMPLATE_ALR: &str = "pub fn build_alr() -> Vec<u8> { Vec::new() }\n";

pub fn generate_missing(engine_path: &Path, missing: &[String]) -> Result<Vec<String>> {
    let mut written = Vec::new();
    for trait_name in missing {
        let (file, content) = match trait_name.as_str() {
            "RequiresDIM" => ("dim.rs", TEMPLATE_DIM),
            "RequiresRuleset" => ("ruleset.rs", TEMPLATE_RULESET),
            "ProducesEvidence" => ("ze.rs", TEMPLATE_ZE),
            "ProducesALR" => ("alr.rs", TEMPLATE_ALR),
            _ => continue,
        };
        let path = engine_path.join(file);
        if !path.exists() {
            fs::write(&path, content)
                .with_context(|| format!("failed to write {}", path.display()))?;
            written.push(path.display().to_string());
        }
    }
    Ok(written)
}
