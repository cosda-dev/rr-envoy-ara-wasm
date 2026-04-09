mod report;
mod rules;
mod scanner;

use anyhow::Result;
use clap::Parser;
use report::print;
use scanner::{scan_workspace, summarize};

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, default_value = ".")]
    path: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let findings = scan_workspace(&args.path)?;
    let summary = summarize(&findings);
    print(&findings, &summary);

    if summary.critical > 0 {
        std::process::exit(1);
    }
    Ok(())
}
