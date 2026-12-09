use bqs_math::{domain::*, evidence::*, math::*, Error};
use num_bigint::{BigInt, BigUint};
use std::collections::BTreeSet;
fn r(n: i128, d: i128) -> Rational {
    ratio(n.into(), d.into()).unwrap()
}
fn p(n: i128, d: i128) -> Probability {
    Probability::new(r(n, d)).unwrap()
}
fn context() -> Context {
    Context {
        experiment: "synthetic".into(),
        unit: Unit::OracleQueries,
        budget: BigUint::from(1u8) << 128usize,
    }
}
fn claim(v: Value) -> Bound {
    Bound::new(
        context(),
        v,
        Status::Established,
        "fixture",
        BTreeSet::new(),
    )
    .unwrap()
}
#[test]
fn identity_boundaries() {
    assert_eq!(
        KeyId::try_from(u128::from(u64::MAX)).unwrap().value(),
        u64::MAX
    );
    assert!(GenerationId::try_from(u128::MAX).is_err());
    assert!(CommitmentId::try_from(&[0u8; 31][..]).is_err());
    assert!(Outpoint::new(&[0; 32], u64::MAX).is_err());
    assert!(Outpoint::new(&[0; 32], 0).is_ok());
    assert!(Digest320::try_from(&[0; 40][..]).is_ok());
    assert!(Digest512::try_from(&[0; 63][..]).is_err());
}
#[test]
fn layout_vectors() {
    for (offset, count) in [(86, 1), (150, 2), (150, 67)] {
        let fields: Vec<_> = (0..count).map(|i| Bytes([i as u8; 32])).collect();
        let mut msg = vec![0; offset];
        msg.extend(concatenate(&fields).unwrap());
        for (i, w) in fields.iter().enumerate() {
            assert_eq!(project::<32>(&msg, offset, count, i), Ok(*w));
        }
        assert_eq!(project::<32>(&msg, offset, count, count), Err(Error::Index));
        msg.pop();
        assert_eq!(project::<32>(&msg, offset, count, 0), Err(Error::Width));
    }
    assert_eq!(project::<32>(&[], usize::MAX, 1, 0), Err(Error::Size));
}
#[test]
fn budget_vectors() {
    let den = 100_000_000_000_000_000_000i128;
    let u = p(59865457394299, den);
    let slack = p(49999940134542605701, den);
    assert_eq!(bounded_sum(&u, &slack), p(1, 2));
    for (n, expected) in [(den / 2 - 1, true), (den / 2, false), (den / 2 + 1, false)] {
        assert_eq!(p(n, den).below_half(), expected);
    }
    assert_eq!(r(2, -4), r(-1, 2));
    assert_eq!(ratio(1.into(), 0.into()), Err(Error::ZeroDenominator));
    assert!(Probability::new(r(-1, 2)).is_err());
    assert!(Probability::new(r(3, 2)).is_err());
    assert_eq!(bounded_sum(&p(3, 4), &p(3, 4)), p(1, 1));
    let q = (BigUint::from(1u8) << 128usize) + BigUint::from(34u8);
    let b = Probability::new(ratio(1.into(), BigInt::from(q.clone()) * 8).unwrap()).unwrap();
    assert_eq!(hybrid(&p(0, 1), &p(1, 8), &b, &q), r(9, 64));
    assert_eq!(hybrid(&p(1, 8), &p(1, 8), &b, &q), r(17, 64));
}
#[test]
fn enclosures() {
    assert_eq!(
        amplitude_square(&p(1, 4), &p(1, 16), 16).unwrap(),
        (r(9, 16), r(9, 16))
    );
    let (lo, hi) = amplitude_square(&p(1, 2), &p(1, 3), 32).unwrap();
    let base = r(5, 6);
    let l = lo - base.clone();
    let u = hi - base;
    assert!(l.clone() * l <= r(2, 3));
    assert!(u.clone() * u >= r(2, 3));
    assert_eq!(adverse_abort(&p(3, 4), &p(1, 4)), p(7, 16));
}
#[test]
fn evidence_rules() {
    let a = claim(Value::Known(p(1, 4)));
    let b = claim(Value::Known(p(1, 3)));
    let result = a
        .compose(&b, Operation::JointMinimum, "both events necessary")
        .unwrap();
    assert_eq!(result.value(), a.value());
    assert_eq!(result.status(), Status::Conditional);
    assert!(!result.meets_established_threshold());
    let unknown = claim(Value::Unknown("missing".into()));
    assert!(matches!(
        a.compose(&unknown, Operation::Transfer, "coverage")
            .unwrap()
            .value(),
        Value::Unknown(_)
    ));
    let mut ctx = context();
    ctx.unit = Unit::SigningRequests;
    let other = Bound::new(
        ctx,
        b.value().clone(),
        Status::Unqualified,
        "fixture",
        BTreeSet::new(),
    )
    .unwrap();
    assert!(!other.meets_established_threshold());
    assert!(matches!(
        a.compose(&other, Operation::Union, "coverage"),
        Err(Error::Context)
    ));
    assert_eq!(
        account(&a, &[b], "partition").unwrap().value(),
        &Value::Known(p(7, 12))
    );
}
#[test]
fn tagged_layouts() {
    for (kind, offset, count, tag) in [
        (Layout::Prf, 86, 1, 5),
        (Layout::Chain, 86, 1, 0),
        (Layout::Tree, 150, 2, 2),
        (Layout::Endpoints, 150, 67, 1),
    ] {
        let mut msg = vec![0; offset + 32 * count];
        msg[offset - 13] = tag;
        for i in 0..count {
            let w = std::array::from_fn::<_, 32, _>(|j| (i + j) as u8);
            msg[offset + 32 * i..offset + 32 * (i + 1)].copy_from_slice(&w);
            assert_eq!(kind.slot(&msg, i), Ok(Bytes(w)));
        }
        assert!(kind.slot(&msg, count).is_err());
        msg[32] = 1;
        assert_eq!(kind.slot(&msg, 0), Err(Error::Encoding));
        msg[32] = 0;
        msg[offset - 13] ^= 1;
        assert_eq!(kind.slot(&msg, 0), Err(Error::Encoding));
        msg.pop();
        assert_eq!(kind.slot(&msg, 0), Err(Error::Width));
    }
}
#[test]
fn equal_share() {
    let half = r(1, 2);
    let u = r(59865457394299, 100000000000000000000);
    let k = Rational::from_integer(BigInt::from(1u8) << 40usize);
    let cap = (half.clone() - u.clone()) / k.clone();
    assert_eq!(&u + &k * &cap, half);
    assert!(&u + &k * &cap / r(2, 1) < half);
    assert!(&u + (k + r(1, 1)) * cap > half);
}
