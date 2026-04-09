use crate::instruction::MsisInstruction;
use crate::table::lookup_spec;

pub fn total_energy_tick(instructions: &[MsisInstruction]) -> u64 {
    let mut total = 0u64;
    let mut i = 0;
    while i < instructions.len() {
        if let Some(spec) = lookup_spec(instructions[i].op) {
            total = total.saturating_add(spec.energy_tick);
        }
        i += 1;
    }
    total
}

pub fn estimate_critical_path_latency(instructions: &[MsisInstruction]) -> u32 {
    let mut latency = 0u32;
    let mut i = 0;
    while i < instructions.len() {
        if let Some(spec) = lookup_spec(instructions[i].op) {
            latency = latency.saturating_add(spec.latency);
        }
        i += 1;
    }
    latency
}
