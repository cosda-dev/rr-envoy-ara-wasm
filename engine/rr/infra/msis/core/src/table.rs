use crate::op::MsisOp;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpSpec {
    pub op: MsisOp,
    pub energy_tick: u64,
    pub latency: u32,
    pub deterministic: bool,
    pub traceable: bool,
}

const OP_TABLE: [OpSpec; 17] = [
    OpSpec { op: MsisOp::Add, energy_tick: 3, latency: 1, deterministic: true, traceable: true },
    OpSpec { op: MsisOp::Sub, energy_tick: 3, latency: 1, deterministic: true, traceable: true },
    OpSpec { op: MsisOp::Mul, energy_tick: 5, latency: 2, deterministic: true, traceable: true },
    OpSpec { op: MsisOp::Div, energy_tick: 8, latency: 3, deterministic: true, traceable: true },
    OpSpec { op: MsisOp::Eq, energy_tick: 2, latency: 1, deterministic: true, traceable: true },
    OpSpec { op: MsisOp::And, energy_tick: 2, latency: 1, deterministic: true, traceable: true },
    OpSpec { op: MsisOp::Or, energy_tick: 2, latency: 1, deterministic: true, traceable: true },
    OpSpec { op: MsisOp::Not, energy_tick: 2, latency: 1, deterministic: true, traceable: true },
    OpSpec { op: MsisOp::If, energy_tick: 5, latency: 2, deterministic: true, traceable: true },
    OpSpec { op: MsisOp::Loop, energy_tick: 9, latency: 3, deterministic: true, traceable: true },
    OpSpec { op: MsisOp::Return, energy_tick: 1, latency: 1, deterministic: true, traceable: true },
    OpSpec { op: MsisOp::Load, energy_tick: 6, latency: 2, deterministic: true, traceable: true },
    OpSpec { op: MsisOp::Store, energy_tick: 7, latency: 2, deterministic: true, traceable: true },
    OpSpec { op: MsisOp::Read, energy_tick: 10, latency: 4, deterministic: true, traceable: true },
    OpSpec { op: MsisOp::Write, energy_tick: 10, latency: 4, deterministic: true, traceable: true },
    OpSpec { op: MsisOp::Hash, energy_tick: 15, latency: 5, deterministic: true, traceable: true },
    OpSpec { op: MsisOp::Verify, energy_tick: 25, latency: 8, deterministic: true, traceable: true },
];

pub fn lookup_spec(op: MsisOp) -> Option<OpSpec> {
    let mut i = 0;
    while i < OP_TABLE.len() {
        let item = OP_TABLE[i];
        if item.op == op {
            return Some(item);
        }
        i += 1;
    }
    None
}
