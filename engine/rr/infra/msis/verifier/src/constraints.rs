use alloc::vec::Vec;

use rr_infra_msis_core::{verify_program as verify_program_shape, MsisInstruction, MsisOp, MsisType, VerifyPolicy};

use crate::error::{Result, VerifyError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstraintKind {
    Arithmetic,
    Boolean,
    Range,
    HashConsistency,
    MemoryAccess,
    DependencyOrder,
    TypeRelation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstraintStatus {
    Satisfied,
    Unsatisfied,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Constraint {
    pub instruction_id: u32,
    pub op: MsisOp,
    pub kind: ConstraintKind,
    pub status: ConstraintStatus,
    pub code: &'static str,
    pub detail: &'static str,
}

pub fn build_constraints(program: &[MsisInstruction]) -> Result<Vec<Constraint>> {
    verify_program_shape(program, VerifyPolicy::strict()).map_err(|_| VerifyError::ProgramInvalid)?;

    let mut constraints = Vec::with_capacity(program.len() * 3);

    let mut last_store_output = 0u32;
    for inst in program {
        push_base_constraints(inst, &mut constraints);

        match inst.op {
            MsisOp::Div => {
                let status = if inst.inputs[1] == 0 {
                    ConstraintStatus::Unsatisfied
                } else {
                    ConstraintStatus::Satisfied
                };
                constraints.push(Constraint {
                    instruction_id: inst.id,
                    op: inst.op,
                    kind: ConstraintKind::Arithmetic,
                    status,
                    code: "divisor_non_zero",
                    detail: "DIV requires non-zero divisor reference",
                });
            }
            MsisOp::Loop => {
                let status = if inst.inputs[0] == 0 {
                    ConstraintStatus::Unsatisfied
                } else {
                    ConstraintStatus::Satisfied
                };
                constraints.push(Constraint {
                    instruction_id: inst.id,
                    op: inst.op,
                    kind: ConstraintKind::Range,
                    status,
                    code: "loop_bounded",
                    detail: "LOOP requires bounded iteration reference",
                });
            }
            MsisOp::Store => {
                let status = if last_store_output != 0 && last_store_output == inst.output {
                    ConstraintStatus::Unsatisfied
                } else {
                    ConstraintStatus::Satisfied
                };
                constraints.push(Constraint {
                    instruction_id: inst.id,
                    op: inst.op,
                    kind: ConstraintKind::MemoryAccess,
                    status,
                    code: "no_shared_mutable_alias",
                    detail: "STORE cannot alias previous mutable output in same scope",
                });
                last_store_output = inst.output;
            }
            MsisOp::Hash => {
                let status = if inst.ty == MsisType::Bytes {
                    ConstraintStatus::Satisfied
                } else {
                    ConstraintStatus::Unsatisfied
                };
                constraints.push(Constraint {
                    instruction_id: inst.id,
                    op: inst.op,
                    kind: ConstraintKind::HashConsistency,
                    status,
                    code: "hash_output_bytes",
                    detail: "HASH output must be bytes",
                });
            }
            MsisOp::Eq | MsisOp::And | MsisOp::Or | MsisOp::Not => {
                let status = if inst.ty == MsisType::Bool {
                    ConstraintStatus::Satisfied
                } else {
                    ConstraintStatus::Unsatisfied
                };
                constraints.push(Constraint {
                    instruction_id: inst.id,
                    op: inst.op,
                    kind: ConstraintKind::TypeRelation,
                    status,
                    code: "bool_op_output_bool",
                    detail: "Boolean operation output must be bool",
                });
            }
            _ => {}
        }
    }

    Ok(constraints)
}

fn push_base_constraints(inst: &MsisInstruction, out: &mut Vec<Constraint>) {
    out.push(Constraint {
        instruction_id: inst.id,
        op: inst.op,
        kind: ConstraintKind::DependencyOrder,
        status: ConstraintStatus::Satisfied,
        code: "ordered_instruction_ids",
        detail: "Instruction IDs are assumed topo-ordered by encoder",
    });

    let memory_status = if inst.output == 0 {
        ConstraintStatus::Unsatisfied
    } else {
        ConstraintStatus::Satisfied
    };
    out.push(Constraint {
        instruction_id: inst.id,
        op: inst.op,
        kind: ConstraintKind::MemoryAccess,
        status: memory_status,
        code: "output_ref_non_zero",
        detail: "Output reference must be non-zero",
    });
}
