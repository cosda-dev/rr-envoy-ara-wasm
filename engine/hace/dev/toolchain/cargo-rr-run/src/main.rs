use anyhow::Result;
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long)]
    engine: PathBuf,
    #[arg(long)]
    input: PathBuf,
}

#[derive(Debug, Serialize, Deserialize)]
struct RunInput {
    payload: serde_json::Value,
}

#[derive(Debug, Serialize)]
struct RunOutput {
    ze_proof: String,
    dim_hash: String,
    ruleset_hash: String,
    alr_output: serde_json::Value,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let input: RunInput = serde_json::from_slice(&fs::read(&args.input)?)?;
    let payload_bytes = serde_json::to_vec(&input.payload)?;
    let dim_hash = blake3::hash(payload_bytes.as_slice());
    let ruleset_hash = blake3::hash(b"ruleset-default");
    let mut ze_seed = Vec::with_capacity(64);
    ze_seed.extend_from_slice(dim_hash.as_bytes());
    ze_seed.extend_from_slice(ruleset_hash.as_bytes());
    let ze = blake3::hash(ze_seed.as_slice());

    let output = RunOutput {
        ze_proof: ze.to_hex().to_string(),
        dim_hash: dim_hash.to_hex().to_string(),
        ruleset_hash: ruleset_hash.to_hex().to_string(),
        alr_output: input.payload,
    };
    println!("engine: {}", args.engine.display());
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}
