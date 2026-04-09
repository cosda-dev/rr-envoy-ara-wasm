mod fixer;

use anyhow::{Context, Result};
use clap::Parser;
use rr_toolchain_engine_template::generate_missing;
use std::{fs, path::PathBuf};
use walkdir::WalkDir;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, default_value = ".")]
    path: PathBuf,
    #[arg(long)]
    apply: bool,
    #[arg(long)]
    dry_run: bool,
    #[arg(long)]
    strict: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let apply = args.apply && !args.dry_run;

    let mut touched = 0usize;
    let mut skipped = 0usize;
    let mut generated = 0usize;

    for entry in WalkDir::new(&args.path) {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }

        let content = fs::read_to_string(path)
            .with_context(|| format!("failed reading {}", path.display()))?;
        let rewritten = fixer::rewrite_source(content.as_str())
            .with_context(|| format!("failed rewriting {}", path.display()))?;

        if rewritten != content {
            touched += 1;
            if apply {
                let backup = path.with_extension("rs.bak");
                fs::write(&backup, &content)
                    .with_context(|| format!("failed backup {}", backup.display()))?;
                fs::write(path, rewritten.as_bytes())
                    .with_context(|| format!("failed write {}", path.display()))?;
                println!("rewritten {}", path.display());
            } else {
                println!("would rewrite {}", path.display());
            }
        } else {
            skipped += 1;
        }
    }

    // Optional skeleton generation for missing contract modules.
    // This is filename-based fallback when engine layout is incomplete.
    for candidate in ["dim.rs", "ruleset.rs", "ze.rs", "alr.rs"] {
        let p = args.path.join(candidate);
        if !p.exists() {
            let missing = vec![trait_from_file(candidate).to_string()];
            let files = generate_missing(&args.path, &missing)?;
            generated += files.len();
        }
    }

    println!(
        "rr-fix summary: touched={}, skipped={}, generated={}, mode={}",
        touched,
        skipped,
        generated,
        if apply { "apply" } else { "dry-run" }
    );

    if args.strict && touched > 0 && !apply {
        anyhow::bail!("strict mode: rewrites needed, rerun with --apply");
    }
    Ok(())
}

fn trait_from_file(file: &str) -> &'static str {
    match file {
        "dim.rs" => "RequiresDIM",
        "ruleset.rs" => "RequiresRuleset",
        "ze.rs" => "ProducesEvidence",
        "alr.rs" => "ProducesALR",
        _ => "Unknown",
    }
}
