use anyhow::{bail, Result};
use std::process::Command;

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() {
        bail!("usage: rr <validate|nostd-audit|nostd-ast-audit|hygiene-fix|hygiene-audit|attr-validate|seal|fix|pack|doc|run> [args]");
    }

    let cmd = match args.remove(0).as_str() {
        "validate" => "cargo-rr-validate",
        "nostd-audit" => "cargo-rr-nostd-audit",
        "nostd-ast-audit" => "cargo-rr-nostd-ast-audit",
        "hygiene-fix" => "cargo-rr-hygiene-fix",
        "hygiene-audit" => "cargo-rr-hygiene-audit",
        "attr-validate" => "cargo-rr-attr-validate",
        "seal" => "cargo-rr-seal",
        "fix" => "cargo-rr-fix",
        "pack" => "cargo-rr-pack",
        "doc" => "cargo-rr-doc",
        "run" => "cargo-rr-run",
        other => bail!("unknown subcommand: {}", other),
    };

    let status = Command::new(cmd).args(args).status()?;
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
    Ok(())
}
