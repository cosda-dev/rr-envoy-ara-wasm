use anyhow::{Context, Result};
use clap::Parser;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long)]
    engine: PathBuf,
    #[arg(long, default_value = "wasm32-unknown-unknown")]
    target: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    build_wasm(&args.engine, &args.target)?;

    let engine_id = args
        .engine
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown-engine");
    let artifact = args
        .engine
        .join("target")
        .join(&args.target)
        .join("release");

    let mut packed_any = false;
    for entry in fs::read_dir(&artifact).with_context(|| artifact.display().to_string())? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("wasm") {
            continue;
        }
        packed_any = true;
        let bytes = fs::read(&path)?;
        let hash = blake3::hash(&bytes).to_hex().to_string();
        let manifest = format!(
            "manifest:\n  engine_id: \"{}\"\n  version: \"1.0\"\n  hash: \"blake3:{}\"\n  abi:\n    - execute(input) -> output\n",
            engine_id, hash
        );
        let out_manifest = path.with_extension("manifest.ail");
        fs::write(&out_manifest, manifest)?;
        println!("packed {} + {}", path.display(), out_manifest.display());
    }

    if !packed_any {
        println!(
            "no wasm artifact found at {}, build may use different crate layout",
            artifact.display()
        );
    }
    Ok(())
}

fn build_wasm(engine: &PathBuf, target: &str) -> Result<()> {
    let status = Command::new("cargo")
        .arg("build")
        .arg("--release")
        .arg("--target")
        .arg(target)
        .current_dir(engine)
        .status()
        .context("failed to run cargo build")?;
    if !status.success() {
        anyhow::bail!("cargo build failed for {}", engine.display());
    }
    Ok(())
}
