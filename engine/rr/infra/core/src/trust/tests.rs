use super::clock::ClockSnapshot;
use super::engine::TrustEngine;

#[test]
fn test_deterministic_weight() {
    let mut engine = TrustEngine::new();
    engine.register_actor("A".into(), 1.0, 1000);

    let clock = ClockSnapshot::new(1000);
    let w1 = engine.asc_weight("A", &clock);
    let w2 = engine.asc_weight("A", &clock);

    assert!((w1 - w2).abs() < 1e-6);
}

#[test]
fn test_trust_propagation() {
    let mut engine = TrustEngine::new();
    engine.register_actor("A".into(), 1.0, 1000);
    engine.register_actor("B".into(), 1.0, 1000);
    let clock = ClockSnapshot::new(1000);
    let w1 = engine.asc_weight("B", &clock);

    engine.add_trust("A".into(), "B".into(), 0.5, 1000);
    let w2 = engine.asc_weight("B", &clock);

    assert!(w2 > w1);
}

#[test]
fn test_reputation_evolution() {
    let mut engine = TrustEngine::new();
    engine.register_actor("A".into(), 1.0, 1000);

    let clock = ClockSnapshot::new(1000);
    let w1 = engine.asc_weight("A", &clock);
    engine.record_success("A", 1000);
    let w2 = engine.asc_weight("A", &clock);

    assert!(w2 > w1);
}

#[test]
fn test_decay_effect() {
    let mut engine = TrustEngine::new();
    engine.register_actor("A".into(), 1.0, 0);

    let w1 = engine.asc_weight("A", &ClockSnapshot::new(0));
    let w2 = engine.asc_weight("A", &ClockSnapshot::new(1000));

    assert!(w2 < w1);
}
