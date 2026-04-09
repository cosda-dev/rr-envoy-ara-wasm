use rr_infra_dag_core::{hash::hash_bytes, Dag};

use crate::builder::hash_dag;
use crate::types::Alr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyError {
    DagHashMismatch,
    ArtifactMissing,
    ArtifactHashMismatch,
    InvalidAstc,
    CausalityViolation,
    EnergyMismatch,
}

pub struct VerifyInput<'a> {
    pub alr: &'a Alr,
    pub dag: &'a Dag,
    pub artifacts: &'a [Vec<u8>],
    pub max_energy: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyResult {
    pub ok: bool,
    pub errors: Vec<VerifyError>,
}

pub struct AlrVerifier;

impl AlrVerifier {
    pub fn verify(input: VerifyInput<'_>) -> VerifyResult {
        let mut errors = Vec::new();

        if hash_dag(input.dag) != input.alr.dage_hash {
            errors.push(VerifyError::DagHashMismatch);
        }
        if input
            .dag
            .validate_causality()
            .map_err(|_| VerifyError::CausalityViolation)
            .is_err()
        {
            errors.push(VerifyError::CausalityViolation);
        }
        if !input.alr.astc.is_valid() {
            errors.push(VerifyError::InvalidAstc);
        }
        if !verify_artifacts(input.alr, input.artifacts) {
            errors.push(VerifyError::ArtifactHashMismatch);
        }
        if let Some(max) = input.max_energy {
            if input.alr.energy_used > max {
                errors.push(VerifyError::EnergyMismatch);
            }
        }

        VerifyResult {
            ok: errors.is_empty(),
            errors,
        }
    }
}

fn verify_artifacts(alr: &Alr, artifacts: &[Vec<u8>]) -> bool {
    if alr.artifacts.len() != artifacts.len() {
        return false;
    }
    for aref in &alr.artifacts {
        let found = artifacts.iter().any(|a| hash_bytes(a) == aref.hash);
        if !found {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use rr_infra_dag_core::build_from_hasi;

    use super::{AlrVerifier, VerifyInput};
    use crate::{astc::Astc, builder::AlrBuilder};

    #[test]
    fn verifier_accepts_consistent_bundle() {
        let artifacts = vec![b"x".to_vec()];
        let dag = build_from_hasi(b"in", b"out", &artifacts);
        let astc = Astc {
            authority: [1000, 1000, 1000, 1000],
            spatial: [0, 0, 0, 0],
            temporal: 1,
            context_hash: [9u8; 32],
        };
        let alr = AlrBuilder {
            dag: &dag,
            output: b"out",
            artifacts: &artifacts,
            energy_used: 11,
            astc,
        }
        .build()
        .expect("build");

        let res = AlrVerifier::verify(VerifyInput {
            alr: &alr,
            dag: &dag,
            artifacts: &artifacts,
            max_energy: Some(100),
        });
        assert!(res.ok);
    }
}

