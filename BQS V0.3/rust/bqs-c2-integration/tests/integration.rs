//! ENGINEERING-009 integration tests over the unmodified C2-EXP-1 fixture corpus (synthetic public data).
use bqs_c2_exp1::codec::Codec;
use bqs_c2_exp1::frame::Context;
use bqs_c2_exp1::size;
use bqs_c2_exp1::vectors::{Outcome as FixtureOutcome, Record, context_of, decode_hex, evaluate, read};
use bqs_c2_exp1::witness::{ITEM_LEN, WITNESS_LEN};
use bqs_c2_integration::error::IntegrationError;
use bqs_c2_integration::harness::{Harness, Outcome};
use bqs_c2_integration::public::{PublicVerdict, verify_public};
use bqs_c2_lifecycle::Reject as LcReject;
use bqs_c2_lifecycle::model::Event;
use bqs_c2_lifecycle::recovery::{parse_snapshot, reconcile_all, recover, snapshot};

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/c2-exp-1.vec");

type Case = (String, Context, Vec<u8>);

fn records() -> Vec<Record> {
    read(&std::fs::read_to_string(FIXTURE).expect("fixture")).expect("BQS-C2-VEC/1")
}

fn cases(kind: &str) -> Vec<Case> {
    records()
        .iter()
        .filter(|r| r.get("kind") == Ok(kind))
        .map(|r| (r.get("id").unwrap().to_string(), context_of(r).unwrap(), decode_hex(r.get("witness").unwrap()).unwrap()))
        .collect()
}

fn enrolled() -> (Harness, Vec<Case>) {
    let mut h = Harness::default();
    let acc = cases("witness");
    for (id, c, w) in &acc {
        let PublicVerdict::Accepted(f) = verify_public(Codec::global(), c, w) else { panic!("{id} must verify") };
        h.enroll(&f).unwrap();
    }
    (h, acc)
}

#[test]
fn fixture_corpus_and_reference_sizes_preserved() {
    let recs = records();
    assert_eq!(recs.len(), 40);
    assert!(evaluate(&recs).iter().all(|v| v.outcome == FixtureOutcome::Pass), "40/40 fixture records");
    let z = size::single_input(102).unwrap();
    assert_eq!((ITEM_LEN, WITNESS_LEN, z.tx, z.wu, z.vb), (3065, 3069, 3173, 3479, 870));
    assert!(cases("witness").iter().all(|(_, _, w)| w.len() == WITNESS_LEN));
}

#[test]
fn accepted_witnesses_record_mock_releases() {
    let codec = Codec::global();
    let (mut h, acc) = enrolled();
    let mut seen = Vec::new();
    for (id, c, w) in &acc {
        match h.observe(codec, c, w).unwrap() {
            Outcome::Recorded { identity, frame } => seen.push((identity, frame)),
            other => panic!("{id}: {other:?}"),
        }
    }
    let head = h.model.head;
    for (_, c, w) in &acc {
        assert!(matches!(h.observe(codec, c, w).unwrap(), Outcome::Recorded { .. }));
    }
    assert_eq!(h.model.head, head + 3, "retries are journaled");
    for (identity, _) in &seen {
        assert_eq!(h.model.releases(*identity), 1, "an identical frame retry is idempotent");
    }
    assert_eq!(h.journal.replay().unwrap(), h.model);
    assert_eq!(parse_snapshot(&snapshot(&h.model)).unwrap(), h.model);
    assert_eq!(h.verdicts.len(), 6);
}

#[test]
fn public_rejections_never_touch_lifecycle_state() {
    let codec = Codec::global();
    let (mut h, _) = enrolled();
    let before = h.model.clone();
    let rej = cases("witness-reject");
    assert_eq!(rej.len(), 18);
    for (id, c, w) in &rej {
        assert!(matches!(h.observe(codec, c, w), Ok(Outcome::PublicRejected(_))), "{id}");
        assert_eq!(h.model, before, "{id} mutated lifecycle state");
    }
    assert!(h.verdicts.iter().all(|v| matches!(v, PublicVerdict::Rejected(_))));
}

#[test]
fn public_verification_is_pure() {
    let codec = Codec::global();
    for (id, c, w) in cases("witness").iter().chain(&cases("witness-reject")) {
        assert_eq!(verify_public(codec, c, w), verify_public(codec, c, w), "{id}");
    }
}

#[test]
fn lifecycle_refusal_does_not_change_public_verdict() {
    let codec = Codec::global();
    let (mut h, acc) = enrolled();
    let (_, c, w) = &acc[1];
    let PublicVerdict::Accepted(f) = verify_public(codec, c, w) else { panic!("must verify") };
    let id = h.identity_of(&f).unwrap();
    let head = h.model.head;
    h.journal.append(&mut h.model, Event::BeginRecovery { id, snapshot: head }).unwrap();
    let before = h.model.clone();
    assert_eq!(h.observe(codec, c, w).unwrap(), Outcome::LifecycleRefused { identity: id, reason: LcReject::Locked });
    assert_eq!(h.model, before, "a refused release changes nothing");
    assert!(matches!(h.verdicts.last(), Some(PublicVerdict::Accepted(_))), "public verdict unaffected");
    let head = h.model.head;
    h.journal.append(&mut h.model, Event::Reconcile { id, head }).unwrap();
    assert!(matches!(h.observe(codec, c, w).unwrap(), Outcome::Recorded { .. }));
    h.journal.append(&mut h.model, Event::Quarantine { id }).unwrap();
    assert!(matches!(h.observe(codec, c, w).unwrap(), Outcome::LifecycleRefused { reason: LcReject::Terminal, .. }));
}

#[test]
fn cross_component_inconsistencies_are_errors() {
    let codec = Codec::global();
    let acc = cases("witness");
    let (_, c, w) = &acc[0];
    let mut fresh = Harness::default();
    assert_eq!(fresh.observe(codec, c, w), Err(IntegrationError::Inconsistent("accepted witness for an identity that was never enrolled")));
    assert!(fresh.model.ids.is_empty());
    let PublicVerdict::Accepted(f) = verify_public(codec, c, w) else { panic!("must verify") };
    let mut g = f.clone();
    g.top[0] ^= 1;
    let mut wrong_key = Harness::default();
    wrong_key.enroll(&g).unwrap();
    let before = wrong_key.model.clone();
    assert!(matches!(wrong_key.observe(codec, c, w), Err(IntegrationError::Inconsistent(_))));
    assert_eq!(wrong_key.model, before);
    let mut g = f;
    g.position ^= 1;
    let mut wrong_slot = Harness::default();
    wrong_slot.enroll(&g).unwrap();
    assert_eq!(wrong_slot.observe(codec, c, w), Err(IntegrationError::Inconsistent("witness slot is not owned by its identity")));
}

#[test]
fn recovery_preserves_integration_consistency() {
    let codec = Codec::global();
    let (mut h, acc) = enrolled();
    for (_, c, w) in &acc {
        h.observe(codec, c, w).unwrap();
    }
    let mut r = recover(&snapshot(&Default::default()), &h.journal.serialize()).unwrap();
    assert_eq!(r.locked.len(), 3);
    reconcile_all(&mut r).unwrap();
    h.model = r.model;
    h.journal = r.journal;
    for (_, c, w) in &acc {
        assert!(matches!(h.observe(codec, c, w).unwrap(), Outcome::Recorded { .. }));
    }
    assert_eq!(h.journal.replay().unwrap(), h.model);
}

#[test]
fn counter_overflow_is_a_lifecycle_refusal() {
    let codec = Codec::global();
    let (mut h, acc) = enrolled();
    h.model.head = u64::MAX;
    let before = h.model.clone();
    let (_, c, w) = &acc[0];
    assert!(matches!(h.observe(codec, c, w).unwrap(), Outcome::LifecycleRefused { reason: LcReject::CounterOverflow, .. }));
    assert_eq!(h.model, before);
}
