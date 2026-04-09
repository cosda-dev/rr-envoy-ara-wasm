use alloc::vec::Vec;

use rr_ze_lite::{DeterministicHashEngine, Hash32};

use crate::constraints::{Constraint, ConstraintStatus};
use crate::types::Violation;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SolverReport {
    pub satisfied: bool,
    pub violations: Vec<Violation>,
    pub hash: Hash32,
}

pub trait ConstraintSolver {
    fn solve(&self, constraints: &[Constraint]) -> SolverReport;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DeterministicRuleSolver;

impl ConstraintSolver for DeterministicRuleSolver {
    fn solve(&self, constraints: &[Constraint]) -> SolverReport {
        let mut violations = Vec::new();
        let mut rolling = [0u8; 32];

        for c in constraints {
            let status_byte = match c.status {
                ConstraintStatus::Satisfied => 1u8,
                ConstraintStatus::Unsatisfied => 2u8,
                ConstraintStatus::Unknown => 3u8,
            };
            rolling = DeterministicHashEngine::hash_parts(&[
                &rolling,
                &c.instruction_id.to_le_bytes(),
                &[c.op.code()],
                &[status_byte],
                c.code.as_bytes(),
            ]);

            if c.status != ConstraintStatus::Satisfied {
                violations.push(Violation {
                    instruction_id: c.instruction_id,
                    code: c.code,
                    detail: c.detail,
                });
            }
        }

        SolverReport {
            satisfied: violations.is_empty(),
            violations,
            hash: rolling,
        }
    }
}
