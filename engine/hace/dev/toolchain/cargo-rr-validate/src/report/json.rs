use anyhow::Result;

use crate::pipeline::FinalReport;

pub fn print(report: &FinalReport) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(report)?);
    Ok(())
}
