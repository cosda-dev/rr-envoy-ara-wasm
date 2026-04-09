use crate::op::MsisOp;
use crate::types::MsisType;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MsisInstruction {
    pub id: u32,
    pub op: MsisOp,
    pub input_count: u8,
    pub inputs: [u32; 4],
    pub output: u32,
    pub ty: MsisType,
}

impl MsisInstruction {
    pub const fn new(
        id: u32,
        op: MsisOp,
        input_count: u8,
        inputs: [u32; 4],
        output: u32,
        ty: MsisType,
    ) -> Self {
        Self {
            id,
            op,
            input_count,
            inputs,
            output,
            ty,
        }
    }
}
