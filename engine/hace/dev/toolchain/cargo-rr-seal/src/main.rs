use anyhow::Result;
use chrono::Utc;
use clap::Parser;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, default_value = "engine/rr/infra")]
    path: PathBuf,
    #[arg(long, default_value = "rr-infra-core")]
    id: String,
    #[arg(long, default_value = "rr-infra-core.pid")]
    out: PathBuf,
}

#[derive(Serialize)]
struct SealCertificate {
    id: String,
    timestamp: String,
    hash: String,
    status: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let hash = hash_workspace(&args.path)?;

    let cert = SealCertificate {
        id: args.id,
        timestamp: Utc::now().to_rfc3339(),
        hash,
        status: "SEALED".to_string(),
    };

    let output = serde_yaml::to_string(&cert)?;
    fs::write(&args.out, output)?;

    println!("SEALED => {}", args.out.display());
    Ok(())
}

fn hash_workspace(path: &Path) -> Result<String> {
    let mut files = Vec::new();
    for entry in WalkDir::new(path).into_iter().filter_entry(|e| keep_entry(e.path())) {
        let entry = entry?;
        if entry.file_type().is_file() {
            files.push(entry.path().to_path_buf());
        }
    }
    files.sort();

    let mut hasher = Sha256::new();
    for p in files {
        let rel = p.strip_prefix(path).unwrap_or(&p);
        hasher.update(rel.to_string_lossy().as_bytes());
        hasher.update([0u8]);
        hasher.update(fs::read(&p)?);
        hasher.update([0u8]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn keep_entry(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
        return true;
    };
    name != "target" && name != ".git" && name != ".cargo"
}
