use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug, Clone)]
pub struct Args {
    #[arg(long, default_value = "engine")]
    pub path: PathBuf,
    #[arg(long, default_value_t = 95)]
    pub contract_threshold: u8,
    #[arg(long)]
    pub enforce_contract: bool,
    #[arg(long, default_value_t = 0.9)]
    pub min_confidence: f32,
    #[arg(long)]
    pub json: bool,
    #[arg(long)]
    pub strict: bool,
    #[arg(long)]
    pub fix: bool,
    #[arg(long, default_value_t = 2)]
    pub max_fix_iter: u8,
    #[arg(long, default_value_t = true)]
    pub fail_fast: bool,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub path: PathBuf,
    pub contract_threshold: f64,
    pub enforce_contract: bool,
    pub min_confidence: f32,
    pub autofix_enabled: bool,
    pub strict: bool,
    pub json: bool,
    pub max_fix_iter: u8,
    pub fail_fast: bool,
}

impl From<Args> for Config {
    fn from(args: Args) -> Self {
        Self {
            path: args.path,
            contract_threshold: args.contract_threshold as f64,
            enforce_contract: args.enforce_contract,
            min_confidence: args.min_confidence,
            autofix_enabled: args.fix || !args.strict,
            strict: args.strict,
            json: args.json,
            max_fix_iter: args.max_fix_iter.max(1),
            fail_fast: args.fail_fast,
        }
    }
}
