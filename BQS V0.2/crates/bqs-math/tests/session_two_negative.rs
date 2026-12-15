//! S2-03: negative state-machine coverage for abandonment and replacement.
//! Inert synthetic records only; every expected fault follows the existing Model semantics.
use bqs_math::domain::*;
use bqs_math::lifecycle::*;

fn key(i: u128) -> KeyId {
    KeyId::try_from(i).unwrap()
}
fn genid(i: u128) -> GenerationId {
    GenerationId::try_from(i).unwrap()
}
fn occ(i: u128) -> LeafOccurrence {
    LeafOccurrence::try_from(i).unwrap()
}
fn appr(i: u128) -> ApprovalId {
    ApprovalId::try_from(i).unwrap()
}
fn req(i: u128) -> RequestId {
    RequestId::try_from(i).unwrap()
}
fn step(m: &Model, i: u64, e: Event) -> Model {
    m.step(EventId(i), m.writer(), e).unwrap()
}

/// Model with key 0 allocated at occurrence 0, approval 0 granted, request 0 open.
fn approved() -> (Model, Scope) {
    let s = Scope {
        key: key(0),
        occurrence: occ(0),
        context: [9; 32],
    };
    let m = step(&Model::new(Device(0)), 0, Event::Register(genid(0), key(0)));
    let m = step(
        &m,
        1,
        Event::Allocate(key(0), CommitmentId(Bytes([1; 32])), occ(0)),
    );
    let m = step(&m, 2, Event::Approve(appr(0), s.clone()));
    let m = step(&m, 3, Event::Request(req(0), appr(0), s.clone()));
    (m, s)
}

#[test]
fn repeated_abandonment_rejected() {
    let (m, _) = approved();
    let m = step(&m, 4, Event::Abandon(req(0)));
    assert_eq!(
        m.step(EventId(5), m.writer(), Event::Abandon(req(0)))
            .unwrap_err(),
        Fault::Duplicate
    );
}

#[test]
fn abandon_missing_rejected() {
    let (m, _) = approved();
    assert_eq!(
        m.step(EventId(4), m.writer(), Event::Abandon(req(7)))
            .unwrap_err(),
        Fault::Missing
    );
}

#[test]
fn complete_after_abandon_rejected() {
    let (m, s) = approved();
    let m = step(&m, 4, Event::Abandon(req(0)));
    assert_eq!(
        m.step(EventId(5), m.writer(), Event::Complete(req(0), s))
            .unwrap_err(),
        Fault::Duplicate
    );
}

#[test]
fn replace_missing_rejected() {
    let (m, s) = approved();
    assert_eq!(
        m.step(
            EventId(4),
            m.writer(),
            Event::Replace(req(7), req(1), appr(0), s)
        )
        .unwrap_err(),
        Fault::Ineligible
    );
}

#[test]
fn replace_closed_rejected() {
    let (m, s) = approved();
    let m = step(&m, 4, Event::Complete(req(0), s.clone()));
    assert_eq!(
        m.step(
            EventId(5),
            m.writer(),
            Event::Replace(req(0), req(1), appr(0), s)
        )
        .unwrap_err(),
        Fault::Ineligible
    );
}

#[test]
fn duplicate_replacement_identifier_rejected() {
    let (m, s) = approved();
    // open a second request id 1, then try to Replace into the already-used id 1
    let m = step(&m, 4, Event::Approve(appr(1), s.clone()));
    let m = step(&m, 5, Event::Request(req(1), appr(1), s.clone()));
    assert_eq!(
        m.step(
            EventId(6),
            m.writer(),
            Event::Replace(req(0), req(1), appr(0), s)
        )
        .unwrap_err(),
        Fault::Duplicate
    );
}

#[test]
fn mismatched_scope_rejected() {
    let (m, s) = approved();
    let other = Scope {
        context: [1; 32],
        ..s
    };
    assert_eq!(
        m.step(EventId(4), m.writer(), Event::Complete(req(0), other))
            .unwrap_err(),
        Fault::Scope
    );
}

#[test]
fn rejection_leaves_state_unchanged() {
    let (m, s) = approved();
    let before = m.clone();
    let _ = m.step(EventId(4), m.writer(), Event::Abandon(req(7)));
    let _ = m.step(
        EventId(4),
        m.writer(),
        Event::Complete(
            req(0),
            Scope {
                context: [2; 32],
                ..s
            },
        ),
    );
    // step takes &self and returns a fresh Model; the original is never mutated
    assert_eq!(m, before);
    assert!(m.invariants(Device(0)));
}
