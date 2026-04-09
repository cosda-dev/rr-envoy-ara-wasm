use alloc::vec::Vec;

use rr_ze_lite::{LenientSignatureEngine, ProofVerifier, ZELiteProofEngine};

use crate::aggregator::{AggregationInput, ProofAggregationError, ProofAggregator};
use crate::consensus::FederatedConsensus;
use crate::resolver::ConflictResolver;
use crate::root::RootManager;
use crate::trail::DecisionTrail;
use crate::types::{AbiVersion, GlobalVerdict, NodeVerdict};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FederatedReport {
    pub verdict: GlobalVerdict,
    pub consensus: crate::types::GlobalResult,
    pub trail: DecisionTrail,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FederatedPipelineError {
    EmptyInput,
    NoValidProof,
    Aggregation(ProofAggregationError),
}

pub fn federated_pipeline<C, A, R, X>(
    consensus: &mut C,
    aggregator: &A,
    root_mgr: &mut R,
    resolver: &X,
    inputs: Vec<NodeVerdict>,
) -> Result<FederatedReport, FederatedPipelineError>
where
    C: FederatedConsensus,
    A: ProofAggregator,
    R: RootManager,
    X: ConflictResolver,
{
    if inputs.is_empty() {
        return Err(FederatedPipelineError::EmptyInput);
    }

    let verifier = ZELiteProofEngine::<LenientSignatureEngine>::default();
    let mut trail = DecisionTrail::default();
    let mut valid = Vec::new();
    let mut invalid_proofs = 0usize;

    for verdict in inputs {
        trail.record_input(&verdict);

        let proof_ok = verifier.verify(&verdict.proof) && !verdict.signature.is_empty();
        if proof_ok {
            consensus.submit(verdict.clone());
            trail.record_proof_accepted(&verdict);
            valid.push(verdict);
        } else {
            invalid_proofs = invalid_proofs.saturating_add(1);
            trail.record_proof_rejected(&verdict);
        }
    }

    if valid.is_empty() {
        return Err(FederatedPipelineError::NoValidProof);
    }

    let result = consensus.finalize();
    trail.record_consensus(&result);

    let status = resolver.resolve(&valid, &result, invalid_proofs);
    trail.record_resolution(status, invalid_proofs as u32);

    let aggregated = aggregator
        .aggregate(AggregationInput {
            verdicts: &valid,
            decision: status,
            mmr_root: root_mgr.get_root(),
        })
        .map_err(FederatedPipelineError::Aggregation)?;

    trail.record_aggregation(aggregated.root_hash, aggregated.global_proof.timestamp);
    root_mgr.append(aggregated.root_hash);

    let global_root = root_mgr.get_root();
    trail.record_root(global_root, aggregated.global_proof.timestamp);
    let trail_hash = trail.finalize();

    consensus.reset();

    Ok(FederatedReport {
        verdict: GlobalVerdict {
            abi_version: AbiVersion::V1_0,
            status,
            total_weight: result.total_weight,
            root_hash: global_root,
            trail_hash,
            proof: aggregated,
        },
        consensus: result,
        trail,
    })
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use rr_ze_lite::{ProofBuilder, ProofInput, ZELiteProofEngine};

    use crate::aggregator::{DeterministicProofAggregator, ProofAggregator};
    use crate::consensus::WeightedFederatedConsensus;
    use crate::resolver::DefaultConflictResolver;
    use crate::root::{RollingRootManager, RootManager};
    use crate::types::{GlobalDecision, NodeDecision, NodeVerdict};

    use super::{federated_pipeline, FederatedPipelineError};

    fn node_verdict(
        node_seed: u8,
        decision: NodeDecision,
        weight: u32,
        execution_seed: u8,
    ) -> NodeVerdict {
        let signature = vec![execution_seed; 32];
        let proof =
            ZELiteProofEngine::<rr_ze_lite::LenientSignatureEngine>::default().build(ProofInput {
                execution_hash: [execution_seed; 32],
                dim_hash: [execution_seed.saturating_add(1); 32],
                input_hash: [execution_seed.saturating_add(2); 32],
                consensus_root: [execution_seed.saturating_add(3); 32],
                mmr_root: [0; 32],
                signatures: &[signature.clone()],
                timestamp: execution_seed as u64,
            });

        NodeVerdict {
            node_id: [node_seed; 32],
            decision,
            weight,
            proof,
            signature,
        }
    }

    #[test]
    fn federated_pipeline_approves_weighted_majority() {
        let mut consensus = WeightedFederatedConsensus::new(60);
        let aggregator = DeterministicProofAggregator::default();
        let resolver = DefaultConflictResolver;
        let mut roots = RollingRootManager::default();

        let report = federated_pipeline(
            &mut consensus,
            &aggregator,
            &mut roots,
            &resolver,
            vec![
                node_verdict(1, NodeDecision::Approve, 35, 3),
                node_verdict(2, NodeDecision::Approve, 30, 4),
            ],
        )
        .expect("federated report");

        assert_eq!(report.verdict.status, GlobalDecision::Approve);
        assert_ne!(report.verdict.root_hash, [0; 32]);
        assert!(aggregator.verify(&report.verdict.proof));
        assert!(!roots.generate_proof(0).is_empty());
        assert_eq!(report.trail.valid_inputs, 2);
        assert_eq!(report.trail.invalid_inputs, 0);
    }

    #[test]
    fn federated_pipeline_conflicts_on_split_vote() {
        let mut consensus = WeightedFederatedConsensus::new(60);
        let aggregator = DeterministicProofAggregator::default();
        let resolver = DefaultConflictResolver;
        let mut roots = RollingRootManager::default();

        let report = federated_pipeline(
            &mut consensus,
            &aggregator,
            &mut roots,
            &resolver,
            vec![
                node_verdict(1, NodeDecision::Approve, 35, 3),
                node_verdict(2, NodeDecision::Reject, 40, 4),
            ],
        )
        .expect("federated report");

        assert_eq!(report.verdict.status, GlobalDecision::Conflict);
        assert_eq!(report.consensus.participants, 2);
    }

    #[test]
    fn federated_pipeline_fail_closed_with_invalid_proof() {
        let mut consensus = WeightedFederatedConsensus::new(60);
        let aggregator = DeterministicProofAggregator::default();
        let resolver = DefaultConflictResolver;
        let mut roots = RollingRootManager::default();

        let mut invalid = node_verdict(7, NodeDecision::Approve, 20, 9);
        invalid.signature.clear();

        let report = federated_pipeline(
            &mut consensus,
            &aggregator,
            &mut roots,
            &resolver,
            vec![node_verdict(1, NodeDecision::Approve, 70, 3), invalid],
        )
        .expect("federated report");

        assert_eq!(report.verdict.status, GlobalDecision::Conflict);
        assert_eq!(report.trail.invalid_inputs, 1);
    }

    #[test]
    fn federated_pipeline_rejects_empty_or_invalid_round() {
        let mut consensus = WeightedFederatedConsensus::new(60);
        let aggregator = DeterministicProofAggregator::default();
        let resolver = DefaultConflictResolver;
        let mut roots = RollingRootManager::default();

        let empty = federated_pipeline(&mut consensus, &aggregator, &mut roots, &resolver, vec![]);
        assert_eq!(empty, Err(FederatedPipelineError::EmptyInput));

        let mut only_invalid = node_verdict(5, NodeDecision::Approve, 10, 6);
        only_invalid.signature.clear();
        let invalid_only = federated_pipeline(
            &mut consensus,
            &aggregator,
            &mut roots,
            &resolver,
            vec![only_invalid],
        );
        assert_eq!(invalid_only, Err(FederatedPipelineError::NoValidProof));
    }
}
