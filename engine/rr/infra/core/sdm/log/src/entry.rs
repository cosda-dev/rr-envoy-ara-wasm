//! Log entry format (minimal).

pub type LogId = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogKind {
    Event,
    Audit,
    Receipt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogHeader {
    pub id: LogId,
    pub kind: LogKind,
}
