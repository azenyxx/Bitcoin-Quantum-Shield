#[path = "/home/claude/li/inB/research/v0.2/cp7/rust-key-lifecycle-001/rust/lifecycle_metadata.rs"]
mod lm;
use lm::*;
const K: KeyId = KeyId(1);
const C1: CommitmentId = CommitmentId([1; 32]);
#[test]
fn f081_states_exposed_alongside_violations() {
    let r = validate(PolicyRevision::V0_2, &[Event::Created { key: K, commitment: C1 }, Event::SignatureCounted { key: K, counter: 1 }, Event::Restored { key: K, counter: 0, stage: ExposureStage::A1 }, Event::SignatureCounted { key: K, counter: 5 }]);
    assert_eq!(r.violations.len(), 2);
    assert!(r.states.contains_key(&K));
    println!("F081: violations={} states.counter={} stage={:?} retired={}", r.violations.len(), r.states[&K].counter, r.states[&K].stage, r.states[&K].retired);
}
#[test]
fn f082_restore_beyond_q_policy_has_no_advisory() {
    let r = validate(PolicyRevision::V0_2, &[Event::Created { key: K, commitment: C1 }, Event::Restored { key: K, counter: Q_POLICY + 5, stage: ExposureStage::A2 }]);
    assert!(!r.advisories.iter().any(|a| matches!(a, Advisory::QPolicyExceeded { .. })));
    assert_eq!(r.states[&K].counter, Q_POLICY + 5);
    println!("F082: counter={} advisories={:?}", r.states[&K].counter, r.advisories);
}
