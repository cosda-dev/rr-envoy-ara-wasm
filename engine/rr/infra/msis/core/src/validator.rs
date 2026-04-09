use crate::instruction::MsisInstruction;
use crate::op::MsisOp;
use crate::table::lookup_spec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerifyError {
    UnknownOp,
    InvalidInputArity,
    InvalidOutputRef,
    NonDeterministicOp,
    LoopBoundMissing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerifyPolicy {
    pub strict_determinism: bool,
    pub require_bounded_loop: bool,
}

impl VerifyPolicy {
    pub const fn strict() -> Self {
        Self {
            strict_determinism: true,
            require_bounded_loop: true,
        }
    }
}

pub fn verify_instruction(inst: MsisInstruction, policy: VerifyPolicy) -> Result<(), VerifyError> {
    let spec = lookup_spec(inst.op).ok_or(VerifyError::UnknownOp)?;

    if inst.output == 0 {
        return Err(VerifyError::InvalidOutputRef);
    }

    if policy.strict_determinism && !spec.deterministic {
        return Err(VerifyError::NonDeterministicOp);
    }

    let expected_min_inputs = match inst.op {
        MsisOp::Not | MsisOp::Return | MsisOp::Load | MsisOp::Read | MsisOp::Hash => 1,
        MsisOp::Store | MsisOp::Write | MsisOp::Add | MsisOp::Sub | MsisOp::Mul | MsisOp::Div
        | MsisOp::Eq | MsisOp::And | MsisOp::Or | MsisOp::Verify => 2,
        MsisOp::If => 3,
        MsisOp::Loop => 4,
        MsisOp::Unknown => return Err(VerifyError::UnknownOp),
    };

    if inst.input_count < expected_min_inputs || inst.input_count > 4 {
        return Err(VerifyError::InvalidInputArity);
    }

    if policy.require_bounded_loop && inst.op == MsisOp::Loop && inst.inputs[0] == 0 {
        return Err(VerifyError::LoopBoundMissing);
    }

    Ok(())
}

pub fn verify_program(instructions: &[MsisInstruction], policy: VerifyPolicy) -> Result<(), VerifyError> {
    let mut i = 0;
    while i < instructions.len() {
        verify_instruction(instructions[i], policy)?;
        i += 1;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::types::MsisType;

    use super::{verify_instruction, verify_program, VerifyError, VerifyPolicy};
    use crate::instruction::MsisInstruction;
    use crate::op::MsisOp;

    #[test]
    fn valid_add_instruction_passes() {
        let inst = MsisInstruction::new(1, MsisOp::Add, 2, [10, 11, 0, 0], 12, MsisType::I64);
        assert!(verify_instruction(inst, VerifyPolicy::strict()).is_ok());
    }

    #[test]
    fn loop_without_bound_fails() {
        let inst = MsisInstruction::new(1, MsisOp::Loop, 4, [0, 2, 3, 4], 9, MsisType::I64);
        let err = verify_instruction(inst, VerifyPolicy::strict()).expect_err("loop must be bounded");
        assert_eq!(err, VerifyError::LoopBoundMissing);
    }

    #[test]
    fn program_validation_passes_for_small_graph() {
        let program = [
            MsisInstruction::new(1, MsisOp::Add, 2, [1, 2, 0, 0], 3, MsisType::I64),
            MsisInstruction::new(2, MsisOp::Hash, 1, [3, 0, 0, 0], 4, MsisType::Bytes),
        ];
        assert!(verify_program(&program, VerifyPolicy::strict()).is_ok());
    }
}
