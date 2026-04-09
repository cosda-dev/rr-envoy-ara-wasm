mod config;
mod pipeline;
mod report;

use anyhow::Result;
use clap::Parser;
use config::{Args, Config};

fn main() -> Result<()> {
    let args = Args::parse();
    let cfg = Config::from(args);
    let final_report = pipeline::run_pipeline(&cfg)?;

    if cfg.json {
        report::json::print(&final_report)?;
    } else {
        report::human::print(&final_report);
    }
    Ok(())
}
