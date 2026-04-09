use rr_infra_dag_core::{hash::hash_bytes, Dag};

use crate::astc::Astc;
use crate::types::{Alr, AlrStatus, ArtifactRef};
use crate::verifier::VerifyError;

pub struct AlrBuilder<'a> {
    pub dag: &'a Dag,
    pub output: &'a [u8],
    pub artifacts: &'a [Vec<u8>],
    pub energy_used: u64,
    pub astc: Astc,
}

impl<'a> AlrBuilder<'a> {
    pub fn build(self) -> Result<Alr, VerifyError> {
        self.validate()?;

        let dage_hash = hash_dag(self.dag);
        let status = if self.output.is_empty() {
            AlrStatus::Rejected
        } else {
            AlrStatus::Accepted
        };

        Ok(Alr {
            status,
            output: self.output.to_vec(),
            artifacts: self.build_artifact_refs(),
            dage_hash,
            energy_used: self.energy_used,
            astc: self.astc,
            proof: None,
        })
    }

    fn validate(&self) -> Result<(), VerifyError> {
        self.dag
            .validate_causality()
            .map_err(|_| VerifyError::CausalityViolation)?;

        let dag_artifact_count = self
            .dag
            .nodes
            .iter()
            .filter(|n| matches!(n.kind, rr_infra_dag_core::NodeKind::Artifact))
            .count();
        if dag_artifact_count != self.artifacts.len() {
            return Err(VerifyError::ArtifactMissing);
        }

        if !self.astc.is_valid() {
            return Err(VerifyError::InvalidAstc);
        }
        Ok(())
    }

    fn build_artifact_refs(&self) -> Vec<ArtifactRef> {
        self.artifacts
            .iter()
            .map(|a| {
                let h = hash_bytes(a);
                ArtifactRef {
                    id: h,
                    hash: h,
                    size: a.len() as u32,
                }
            })
            .collect()
    }
}

pub fn hash_dag(dag: &Dag) -> [u8; 32] {
    let mut bytes = Vec::new();
    let mut nodes = dag.nodes.clone();
    nodes.sort_by_key(|n| n.id);
    for n in nodes {
        bytes.extend_from_slice(&n.id);
        bytes.push(n.kind.as_tag());
    }
    let mut edges = dag.edges.clone();
    edges.sort_by_key(|e| (e.from, e.to));
    for e in edges {
        bytes.extend_from_slice(&e.from);
        bytes.extend_from_slice(&e.to);
    }
    hash_bytes(&bytes)
}

#[cfg(test)]
mod tests {
    use rr_infra_dag_core::build_from_hasi;

    use super::AlrBuilder;
    use crate::astc::Astc;
    use crate::types::AlrStatus;

    #[test]
    fn build_accepts_valid_graph() {
        let artifacts = vec![b"proof-a".to_vec()];
        let dag = build_from_hasi(b"in", b"out", &artifacts);
        let astc = Astc {
            authority: [2500, 2500, 2500, 2500],
            spatial: [1, 2, 3, 4],
            temporal: 1,
            context_hash: [1u8; 32],
        };
        let alr = AlrBuilder {
            dag: &dag,
            output: b"out",
            artifacts: &artifacts,
            energy_used: 42,
            astc,
        }
        .build()
        .expect("build");
        assert_eq!(alr.status, AlrStatus::Accepted);
    }
}

