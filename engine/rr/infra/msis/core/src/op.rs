#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MsisOp {
    Add = 0x01,
    Sub = 0x02,
    Mul = 0x03,
    Div = 0x04,
    Eq = 0x10,
    And = 0x11,
    Or = 0x12,
    Not = 0x13,
    If = 0x20,
    Loop = 0x21,
    Return = 0x22,
    Load = 0x30,
    Store = 0x31,
    Read = 0x40,
    Write = 0x41,
    Hash = 0x50,
    Verify = 0x51,
    Unknown = 0xFF,
}

impl MsisOp {
    pub fn from_code(code: u8) -> Self {
        match code {
            0x01 => Self::Add,
            0x02 => Self::Sub,
            0x03 => Self::Mul,
            0x04 => Self::Div,
            0x10 => Self::Eq,
            0x11 => Self::And,
            0x12 => Self::Or,
            0x13 => Self::Not,
            0x20 => Self::If,
            0x21 => Self::Loop,
            0x22 => Self::Return,
            0x30 => Self::Load,
            0x31 => Self::Store,
            0x40 => Self::Read,
            0x41 => Self::Write,
            0x50 => Self::Hash,
            0x51 => Self::Verify,
            _ => Self::Unknown,
        }
    }

    pub const fn code(self) -> u8 {
        self as u8
    }

    pub const fn canonical_name(self) -> &'static str {
        match self {
            Self::Add => "ADD",
            Self::Sub => "SUB",
            Self::Mul => "MUL",
            Self::Div => "DIV",
            Self::Eq => "EQ",
            Self::And => "AND",
            Self::Or => "OR",
            Self::Not => "NOT",
            Self::If => "IF",
            Self::Loop => "LOOP",
            Self::Return => "RETURN",
            Self::Load => "LOAD",
            Self::Store => "STORE",
            Self::Read => "READ",
            Self::Write => "WRITE",
            Self::Hash => "HASH",
            Self::Verify => "VERIFY",
            Self::Unknown => "UNKNOWN",
        }
    }
}
