use bqs_math::{
    admission::{Fault, Outcome},
    diagnostic::*,
    domain::*,
    lifecycle::{Device, Event},
};
fn request(version: u64, change: Change) -> Request {
    Request {
        id: version,
        version,
        epoch: 0,
        actor: Device(1),
        change,
    }
}
fn register(v: u64, i: u128) -> Request {
    request(
        v,
        Change::Lifecycle(Event::Register(
            GenerationId::try_from(i).unwrap(),
            KeyId::try_from(i).unwrap(),
        )),
    )
}
fn admit(v: u64, i: u128, known: bool) -> Request {
    request(
        v,
        Change::Admit(
            KeyId::try_from(i).unwrap(),
            GenerationId::try_from(i).unwrap(),
            LeafOccurrence::try_from(i).unwrap(),
            known,
            vec![0],
        ),
    )
}
#[test]
fn terminal_and_unknown_survive_replay() {
    for known in [true, false] {
        let mut s = Store::new(9, Device(1), 1, 1).unwrap();
        for i in 0..3 {
            s.commit(register(i, i.into()), Boundary::Normal).unwrap();
        }
        assert_eq!(
            s.commit(admit(3, 0, true), Boundary::Normal),
            Ok(Some(Outcome::Accepted(0)))
        );
        assert_eq!(
            s.commit(admit(4, 1, known), Boundary::Normal),
            Ok(Some(if known {
                Outcome::Exhausted
            } else {
                Outcome::Unknown
            }))
        );
        let mut restored = Store::recover(&s.snapshot(), Some(&s)).unwrap();
        assert_eq!(
            restored.commit(admit(5, 2, true), Boundary::Normal),
            Err(Error::Admission(if known {
                Fault::Terminal
            } else {
                Fault::Uncertain
            }))
        );
        assert_eq!(restored, s);
    }
}
#[test]
fn interrupt_retry_and_authority() {
    let mut s = Store::new(9, Device(1), 2, 1).unwrap();
    let old = s.snapshot();
    let r = register(0, 1);
    assert_eq!(
        s.commit(r.clone(), Boundary::Before),
        Err(Error::Interrupted)
    );
    assert_eq!(s.snapshot(), old);
    assert_eq!(
        s.commit(r.clone(), Boundary::After),
        Err(Error::Interrupted)
    );
    assert_eq!(s.commit(r, Boundary::Normal), Ok(None));
    assert_eq!(
        s.commit(register(0, 2), Boundary::Normal),
        Err(Error::Conflict)
    );
    let snap = s.snapshot();
    assert!(Store::recover(&old, Some(&s)).is_err());
    assert_eq!(Store::recover(&snap, None), Err(Error::Uncertain));
    let mut bad = snap.clone();
    bad.requests[0] = register(0, 2);
    assert_eq!(Store::recover(&bad, Some(&s)), Err(Error::Uncertain));
    for i in 0..snap.index.len() {
        let mut bad = snap.clone();
        bad.index.truncate(i);
        assert!(Store::recover(&bad, Some(&s)).is_err());
    }
    let mut bad = snap;
    bad.index[3] = 0;
    assert!(Store::recover(&bad, Some(&s)).is_err());
    s.commit(
        request(1, Change::Lifecycle(Event::Transfer(Device(2)))),
        Boundary::Normal,
    )
    .unwrap();
    let mut next = register(2, 3);
    next.actor = Device(2);
    assert_eq!(s.commit(next.clone(), Boundary::Normal), Err(Error::Writer));
    next.epoch = 1;
    s.commit(next, Boundary::Normal).unwrap();
    assert_eq!(s.model().writer(), Device(2));
}
#[test]
fn leaf_width_and_abort_values() {
    use bqs_math::{
        evidence::*,
        math::{Probability, Rational},
    };
    let leaf = SerializedLeaf::new(Bytes([1; 32]), Bytes([2; 32]));
    assert_eq!(leaf.bytes().len(), 70);
    assert_eq!(SerializedLeaf::try_from(&leaf.bytes()[..]).unwrap(), leaf);
    assert!(SerializedLeaf::try_from(&leaf.bytes()[..69]).is_err());
    let mut long = leaf.bytes().to_vec();
    long.push(0);
    assert!(SerializedLeaf::try_from(long.as_slice()).is_err());
    let p = |a: i64, b: i64| Probability::new(Rational::new(a.into(), b.into())).unwrap();
    let bound = |value| {
        Bound::new(
            Context {
                experiment: "toy".into(),
                unit: Unit::OracleQueries,
                budget: 1u32.into(),
            },
            value,
            Status::Established,
            "toy",
            Default::default(),
        )
        .unwrap()
    };
    let b = bound(Value::Known(p(1, 5)));
    for c in [
        CompletionEvidence::Exact(p(3, 4)),
        CompletionEvidence::CertifiedLower(p(3, 4), "receipt".into()),
    ] {
        let result = b.with_adverse_abort(&c, "toy").unwrap();
        assert_eq!(result.value(), &Value::Known(p(2, 5)));
        assert_eq!(result.status(), Status::Conditional);
        assert_eq!(
            bound(Value::Unknown("missing".into()))
                .with_adverse_abort(&c, "toy")
                .unwrap()
                .status(),
            Status::Unqualified
        );
    }
    assert!(b
        .with_adverse_abort(&CompletionEvidence::Upper(p(3, 4)), "toy")
        .is_err());
}
