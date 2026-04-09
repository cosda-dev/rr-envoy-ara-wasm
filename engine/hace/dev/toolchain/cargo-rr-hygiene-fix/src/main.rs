use anyhow::Result;
use clap::Parser;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, default_value = ".")]
    path: PathBuf,
    #[arg(long)]
    apply: bool,
    #[arg(long)]
    backup: bool,
    #[arg(long)]
    inject_deny_warnings: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let mut fixed = 0usize;
    let mut scanned = 0usize;
    let mut roots = 0usize;

    for entry in WalkDir::new(&args.path).into_iter().filter_entry(|e| keep_entry(e.path())) {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }
        scanned += 1;

        let is_root = is_crate_root(path);
        if is_root {
            roots += 1;
            if args.inject_deny_warnings {
                ensure_deny_warnings(path, args.apply, args.backup)?;
            }
            continue;
        }

        if process_module(path, args.apply, args.backup)? {
            println!("FIX: {}", path.display());
            fixed += 1;
        }
    }

    println!(
        "hygiene summary: scanned={}, roots={}, fixed={}, mode={}",
        scanned,
        roots,
        fixed,
        if args.apply { "apply" } else { "dry-run" }
    );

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

fn process_module(path: &Path, apply: bool, backup: bool) -> Result<bool> {
    let content = fs::read_to_string(path)?;
    if !content.contains("#![no_std]") {
        return Ok(false);
    }

    let cleaned = content
        .lines()
        .filter(|line| !line.trim().starts_with("#![no_std]"))
        .collect::<Vec<_>>()
        .join("\n");

    if cleaned == content {
        return Ok(false);
    }

    if apply {
        write_with_optional_backup(path, &content, &cleaned, backup)?;
    }
    Ok(true)
}

fn ensure_deny_warnings(path: &Path, apply: bool, backup: bool) -> Result<()> {
    let content = fs::read_to_string(path)?;
    if content.contains("#![deny(warnings)]") {
        return Ok(());
    }
    let mut out = String::new();
    let mut inserted = false;
    for line in content.lines() {
        out.push_str(line);
        out.push('\n');
        if !inserted && line.trim().starts_with("#![no_std]") {
            out.push_str("#![deny(warnings)]\n");
            inserted = true;
        }
    }
    if inserted && apply {
        write_with_optional_backup(path, &content, out.as_str(), backup)?;
        println!("INJECT: {}", path.display());
    }
    Ok(())
}

fn write_with_optional_backup(path: &Path, original: &str, rewritten: &str, backup: bool) -> Result<()> {
    if backup {
        let mut bak = path.to_path_buf();
        if let Some(ext) = bak.extension().and_then(|s| s.to_str()) {
            bak.set_extension(format!("{}.bak", ext));
        } else {
            bak.set_extension("bak");
        }
        fs::write(&bak, original)?;
    }
    fs::write(path, rewritten)?;
    Ok(())
}
