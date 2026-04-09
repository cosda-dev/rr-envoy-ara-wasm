use anyhow::Result;
use cargo_rr_nostd_ast_audit::{load_workspace, scan_path, summarize};
use clap::Parser;
use cargo_rr_nostd_ast_audit::report::print_human;
use std::path::PathBuf;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, default_value = ".")]
    path: PathBuf,
    #[arg(long)]
    json: bool,
    #[arg(long, default_value_t = 0.9)]
    min_confidence: f32,
}

fn main() -> Result<()> {
    let args = Args::parse();
    if let Ok(ws) = load_workspace(&args.path) {
        eprintln!("workspace crates: {}", ws.packages.len());
    }

    let findings = scan_path(&args.path)?;
    let summary = summarize(&findings, args.min_confidence);

    if args.json {
        println!("{}", serde_json::to_string_pretty(&summary)?);
        println!("{}", serde_json::to_string_pretty(&findings)?);
    } else {
        print_human(&findings, &summary);
    }

    if summary.fail_gate {
        std::process::exit(1);
    }
    Ok(())
}
