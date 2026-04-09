use rr_infra_msis_encoder::{decode_program, encode_program};
use rr_ze_lite::DeterministicHashEngine;

use crate::constraints::build_constraints;
use crate::error::{Result, VerifyError};
use crate::solver::ConstraintSolver;
use crate::types::{ProofBundle, VerificationInput, VerificationInvalid, VerificationResult};

pub fn verify_program(
    input: VerificationInput<'_>,
    solver: &dyn ConstraintSolver,
) -> Result<VerificationResult> {
    let encoded = encode_program(input.program).map_err(|_| VerifyError::ConstraintBuildFailed)?;
    let constraints = build_constraints(input.program)?;
    let solver_report = solver.solve(constraints.as_slice());

    let constraint_set_hash = hash_constraints(constraints.as_slice());
    let public_input_hash = DeterministicHashEngine::hash_parts(&[
        &encoded.checksum,
        &input.fah,
        &constraint_set_hash,
    ]);

    if solver_report.satisfied {
        let trace_hash = DeterministicHashEngine::hash_parts(&[
            &encoded.checksum,
            &solver_report.hash,
            &input.fah,
        ]);

        return Ok(VerificationResult::Valid(ProofBundle {
            ir_hash: encoded.checksum,
            constraint_set_hash,
            solver_hash: solver_report.hash,
            trace_hash,
            public_input_hash,
        }));
    }

    Ok(VerificationResult::Invalid(VerificationInvalid {
        violations: solver_report.violations,
    }))
}

pub fn verify_encoded_ir(
    binary: &[u8],
    fah: [u8; 32],
    solver: &dyn ConstraintSolver,
) -> Result<VerificationResult> {
    let decoded = decode_program(binary).map_err(|_| VerifyError::DecodeFailed)?;
    verify_program(
        VerificationInput {
            program: decoded.instructions.as_slice(),
            fah,
        },
        solver,
    )
}

fn hash_constraints(constraints: &[crate::constraints::Constraint]) -> [u8; 32] {
    let mut rolling = [0u8; 32];
    for c in constraints {
        let status = match c.status {
            crate::constraints::ConstraintStatus::Satisfied => 1u8,
            crate::constraints::ConstraintStatus::Unsatisfied => 2u8,
            crate::constraints::ConstraintStatus::Unknown => 3u8,
        };
        rolling = DeterministicHashEngine::hash_parts(&[
            &rolling,
            &c.instruction_id.to_le_bytes(),
            &[c.op.code()],
            &[status],
            c.code.as_bytes(),
        ]);
    }
    rolling
}

#[cfg(test)]
mod tests {
    use rr_infra_msis_core::{MsisInstruction, MsisOp, MsisType};
    use rr_infra_msis_encoder::encode_program;

    use crate::solver::DeterministicRuleSolver;
    use crate::types::{VerificationInput, VerificationResult};
    use crate::verifier::{verify_encoded_ir, verify_program};

    #[test]
    fn valid_program_produces_proof_bundle() {
        let program = [
            MsisInstruction::new(1, MsisOp::Add, 2, [1, 2, 0, 0], 3, MsisType::I64),
            MsisInstruction::new(2, MsisOp::Hash, 1, [3, 0, 0, 0], 4, MsisType::Bytes),
        ];

        let result = verify_program(
            VerificationInput {
                program: &program,
                fah: [7u8; 32],
            },
            &DeterministicRuleSolver,
        )
        .expect("verify");

        match result {
            VerificationResult::Valid(bundle) => {
                assert_ne!(bundle.ir_hash, [0u8; 32]);
                assert_ne!(bundle.public_input_hash, [0u8; 32]);
            }
            VerificationResult::Invalid(_) => panic!("expected valid"),
        }
    }

    #[test]
    fn invalid_program_reports_violation() {
        let program = [
            MsisInstruction::new(1, MsisOp::Store, 2, [2, 3, 0, 0], 9, MsisType::I64),
            MsisInstruction::new(2, MsisOp::Store, 2, [4, 5, 0, 0], 9, MsisType::I64),
        ];

        let result = verify_program(
            VerificationInput {
                program: &program,
                fah: [9u8; 32],
            },
            &DeterministicRuleSolver,
        )
        .expect("verify");

        match result {
            VerificationResult::Invalid(invalid) => {
                assert!(!invalid.violations.is_empty());
                assert_eq!(invalid.violations[0].code, "no_shared_mutable_alias");
            }
            VerificationResult::Valid(_) => panic!("expected invalid"),
        }
    }

    #[test]
    fn verify_encoded_ir_path() {
        let program = [MsisInstruction::new(
            1,
            MsisOp::Div,
            2,
            [3, 0, 0, 0],
            4,
            MsisType::I64,
        )];
        let encoded = encode_program(&program).expect("encode");

        let result = verify_encoded_ir(encoded.bytes.as_slice(), [1u8; 32], &DeterministicRuleSolver)
            .expect("verify");
        match result {
            VerificationResult::Invalid(invalid) => {
                assert_eq!(invalid.violations[0].code, "divisor_non_zero");
            }
            VerificationResult::Valid(_) => panic!("expected invalid"),
        }
    }
}
