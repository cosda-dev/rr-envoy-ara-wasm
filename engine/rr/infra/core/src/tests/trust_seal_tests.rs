use crate::acm::{AcmContext, AcmEngine, AscDecision, AscResult, ConsensusDecision};
use crate::trust::{ClockSnapshot, Reputation, TrustEngine};
use crate::trust_pipeline::{build_acm_context, AscInput};

#[test]
fn test_acm_quorum_approve() {
    let ctx = AcmContext::from_asc_results(
        "p1".to_string(),
        vec![
            AscResult {
                actor_id: "a".into(),
                weight: 0.6,
                decision: AscDecision::Allow,
            },
            AscResult {
                actor_id: "b".into(),
                weight: 0.4,
                decision: AscDecision::Allow,
            },
        ],
        0.66,
    );

    let result = AcmEngine::evaluate(&ctx);
    assert!(matches!(result, ConsensusDecision::Approve));
}

#[test]
fn test_decay_deterministic() {
    let rep = Reputation::new("a".into(), 1.0, 900);
    let score1 = rep.decay(1000);
    let score2 = rep.decay(1000);

    assert!((score1 - score2).abs() < 1e-6);
}

#[test]
fn test_propagation() {
    let mut engine = TrustEngine::new();
    engine.register_actor("a".into(), 1.0, 0);
    engine.register_actor("b".into(), 1.0, 0);
    let score1 = engine.asc_weight("b", &ClockSnapshot::new(0));

    engine.add_trust("a".into(), "b".into(), 1.0, 0);
    let score2 = engine.asc_weight("b", &ClockSnapshot::new(0));

    assert!(score2 > score1);
}

#[test]
fn test_pipeline_build() {
    #[derive(Clone)]
    struct Input {
        id: &'static str,
    }

    impl AscInput for Input {
        fn actor_id(&self) -> &str {
            self.id
        }
    }

    let mut trust = TrustEngine::new();
    trust.register_actor("a".into(), 1.0, 0);
    trust.register_actor("b".into(), 1.0, 0);
    let now = ClockSnapshot::new(1000);

    let inputs = vec![Input { id: "b" }, Input { id: "a" }];
    let mut evaluator = |input: &Input, weight: f32| AscResult {
        actor_id: input.id.into(),
        weight,
        decision: AscDecision::Allow,
    };

    let ctx = build_acm_context("p1".into(), &inputs, &mut evaluator, &trust, now, 0.66);

    assert_eq!(ctx.participants.len(), 2);
    assert_eq!(ctx.participants[0].actor_id, "a");
    assert_eq!(ctx.participants[1].actor_id, "b");
}
