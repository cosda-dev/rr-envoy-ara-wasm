use anyhow::Result;
use clap::Parser;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, default_value = ".")]
    path: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let mut violations = 0usize;

    for entry in WalkDir::new(&args.path).into_iter().filter_entry(|e| keep_entry(e.path())) {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }
        let content = fs::read_to_string(path)?;
        if content.contains("#![no_std]") && !is_crate_root(path) {
            println!("VIOLATION: {}", path.display());
            violations += 1;
        }
    }

    println!("\nTotal violations: {}", violations);
    if violations > 0 {
        std::process::exit(1);
    }
    Ok(())
}

fn keep_entry(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
        return true;
    };
    name != "target" && name != ".git" && name != ".cargo"
}

fn is_crate_root(path: &Path) -> bool {
    let Some(file_name) = path.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    if file_name != "lib.rs" && file_name != "main.rs" {
        return false;
    }
    let Some(src_dir) = path.parent() else {
        return false;
    };
    if src_dir.file_name().and_then(|s| s.to_str()) != Some("src") {
        return false;
    }
    let Some(crate_dir) = src_dir.parent() else {
        return false;
    };
    crate_dir.join("Cargo.toml").exists()
}
