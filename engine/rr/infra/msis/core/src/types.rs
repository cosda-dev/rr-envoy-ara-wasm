#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MsisType {
    I32 = 0x01,
    I64 = 0x02,
    F32 = 0x03,
    Bool = 0x04,
    Bytes = 0x05,
    Vector = 0x06,
    Ref = 0x07,
    Unit = 0x08,
    Unknown = 0xFF,
}

impl MsisType {
    pub fn from_code(code: u8) -> Self {
        match code {
            0x01 => Self::I32,
            0x02 => Self::I64,
            0x03 => Self::F32,
            0x04 => Self::Bool,
            0x05 => Self::Bytes,
            0x06 => Self::Vector,
            0x07 => Self::Ref,
            0x08 => Self::Unit,
            _ => Self::Unknown,
        }
    }

    pub const fn code(self) -> u8 {
        self as u8
    }
}
