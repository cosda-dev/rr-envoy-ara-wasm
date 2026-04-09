use anyhow::Result;
use clap::Parser;
use rr_toolchain_ast::scan_engines;
use std::path::PathBuf;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long)]
    engine: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let reports = scan_engines(&args.engine)?;
    for rep in reports {
        println!("engine_spec:");
        println!("  name: \"{}\"", rep.name);
        println!("  source: \"{}\"", rep.source_file.display());
        println!("  compliant: {}", rep.compliant);
        println!("  score: {:.2}", rep.score);
        println!("  missing_traits: {:?}", rep.missing_traits);
    }
    Ok(())
}
