use bqs_math::{
    admission::{completion, Outcome, Registry},
    domain::*,
    lifecycle::*,
    math::Rational,
};
fn key(i: u128) -> KeyId {
    KeyId::try_from(i).unwrap()
}
fn genid(i: u128) -> GenerationId {
    GenerationId::try_from(i).unwrap()
}
fn occ(i: u128) -> LeafOccurrence {
    LeafOccurrence::try_from(i).unwrap()
}
fn alloc(k: u128, l: u128) -> Event {
    Event::Allocate(key(k), CommitmentId(Bytes([1; 32])), occ(l))
}
fn step(m: &Model, i: u64, e: Event) -> Model {
    m.step(EventId(i), m.writer(), e).unwrap()
}
#[test]
fn histories() {
    let m = step(&Model::new(Device(0)), 0, Event::Register(genid(0), key(0)));
    assert!(m
        .step(EventId(1), Device(0), Event::Register(genid(0), key(1)))
        .is_err());
    let m = step(&m, 1, alloc(0, 0));
    let s = step(&m, 2, Event::Backup(CopyId(3)));
    assert_eq!(
        s.restore_against(&s, CopyId(3), EventId(3))
            .unwrap()
            .generation(key(0)),
        Some(genid(0))
    );
    let m = step(&s, 3, Event::Disclose(key(0)));
    let m = step(&m, 4, Event::Retire(key(0)));
    assert!(s.restore_against(&m, CopyId(3), EventId(5)).is_err());
    assert!(m.step(EventId(5), Device(0), alloc(0, 1)).is_err());
    assert!(m.invariants(Device(0)));
}
#[test]
fn scoped_records() {
    let m = step(&Model::new(Device(0)), 0, Event::Register(genid(0), key(0)));
    let m = step(&m, 1, alloc(0, 0));
    let a = ApprovalId::try_from(0u128).unwrap();
    let q = RequestId::try_from(0u128).unwrap();
    let s = Scope {
        key: key(0),
        occurrence: occ(0),
        context: [4; 32],
    };
    assert!(m
        .step(EventId(2), m.writer(), Event::Request(q, a, s.clone()))
        .is_err());
    let m = step(&m, 2, Event::Approve(a, s.clone()));
    let m = step(&m, 3, Event::Request(q, a, s.clone()));
    let other = Scope {
        context: [7; 32],
        ..s.clone()
    };
    assert!(m
        .step(EventId(4), m.writer(), Event::Complete(q, other))
        .is_err());
    assert!(step(&m, 4, Event::Complete(q, s.clone())).invariants(Device(0)));
    let m = step(&m, 4, Event::Uncertain(key(0)));
    assert!(m
        .step(EventId(5), m.writer(), Event::Complete(q, s))
        .is_err());
}
#[test]
fn admission_and_arithmetic() {
    let mut r = Registry::new(2, 1).unwrap();
    assert_eq!(
        r.admit(genid(0), occ(0), true, &[0]),
        Ok(Outcome::Accepted(0))
    );
    let stale = r.clone();
    assert_eq!(
        r.admit(genid(1), occ(1), true, &[0]),
        Ok(Outcome::Exhausted)
    );
    assert!(Registry::restore(&stale, &r).is_err());
    let mut copy = Registry::restore(&r, &r).unwrap();
    assert!(copy.admit(genid(2), occ(2), true, &[1]).is_err());
    let mut complete = 0;
    for mut tape in 0u32..4096 {
        let mut r = Registry::new(4, 2).unwrap();
        for j in 0..3 {
            let a = [tape % 4, (tape / 4) % 4];
            tape /= 16;
            if r.admit(genid(j), occ(j), true, &a).unwrap() == Outcome::Exhausted {
                break;
            }
            if j == 2 {
                complete += 1
            }
        }
    }
    assert_eq!(complete, 2880);
    assert_eq!(
        completion(4, 3, 2).unwrap().value(),
        &Rational::new(45.into(), 64.into())
    );
    for args in [(0, 0, 1), (2, 3, 1), (2, 2, 0), (100, 99, 100)] {
        assert!(completion(args.0, args.1, args.2).is_err());
    }
}
#[test]
fn explore() {
    let mut layer = vec![Model::new(Device(0))];
    let (mut candidates, mut accepted) = (0usize, 0usize);
    for depth in 0..4 {
        let mut next = vec![];
        for m in layer {
            for k in 0..2 {
                for d in 0..2 {
                    for e in [
                        Event::Register(genid(k), key(k)),
                        alloc(k, k),
                        Event::Disclose(key(k)),
                        Event::Uncertain(key(k)),
                        Event::Retire(key(k)),
                        Event::Transfer(Device(1 - d)),
                    ] {
                        candidates += 1;
                        if let Ok(n) = m.step(EventId(depth), Device(d), e) {
                            assert!(n.invariants(Device(0)));
                            accepted += 1;
                            next.push(n);
                        }
                    }
                }
            }
        }
        layer = next;
    }
    println!("depth=4 candidates={candidates} accepted={accepted} rejected={} invariant_checks={accepted}",candidates-accepted);
}
#[test]
fn corrected_contracts() {
    use bqs_math::{evidence::*, math::Probability};
    use std::collections::BTreeSet;
    let l = SerializedLeaf::new(Bytes([1; 32]), Bytes([2; 32]));
    assert_eq!(SerializedLeaf::try_from(&l.bytes()[..]).unwrap(), l);
    let mut b = *l.bytes();
    b[69] = 0;
    assert!(SerializedLeaf::try_from(&b[..]).is_err());
    let make = |reason: &str| {
        Bound::new(
            Context {
                experiment: "toy".into(),
                unit: Unit::OracleQueries,
                budget: 1u32.into(),
            },
            Value::Unknown(reason.into()),
            Status::Established,
            "toy",
            BTreeSet::new(),
        )
        .unwrap()
    };
    let a = make("one");
    assert_eq!(a.status(), Status::Unqualified);
    let b = a.compose(&make("two"), Operation::Union, "cover").unwrap();
    assert_eq!(b.unknown_reasons().len(), 2);
    let p = Probability::new(Rational::new(1.into(), 2.into())).unwrap();
    assert!(a
        .with_adverse_abort(&CompletionEvidence::Upper(p.clone()), "view")
        .is_err());
    assert!(a
        .with_adverse_abort(
            &CompletionEvidence::CertifiedLower(p.clone(), "receipt".into()),
            "view"
        )
        .is_ok());
    assert!(a
        .with_adverse_abort(&CompletionEvidence::Exact(p), "view")
        .is_ok());
}
#[test]
fn outpoint_order() {
    let tx = std::array::from_fn::<_, 32, _>(|i| i as u8);
    let b = Outpoint::new(&tx, 0x12345678).unwrap().wire_bytes();
    assert_eq!(&b[..32], &tx);
    assert_eq!(&b[32..], &[0x78, 0x56, 0x34, 0x12]);
}
