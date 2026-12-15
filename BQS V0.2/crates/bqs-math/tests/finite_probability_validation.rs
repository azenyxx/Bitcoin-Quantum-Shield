//! CP12.2 regression tests: rational input validation and exact operations (synthetic data).
use bqs_math::finite_probability::{Distribution, DistributionError as E};
use bqs_math::math::Rational;
use std::collections::BTreeMap;

fn q(n: i64, d: i64) -> Rational {
    Rational::new(n.into(), d.into())
}
fn raw(n: i64, d: i64) -> Rational {
    Rational::new_raw(n.into(), d.into())
}
fn die() -> Distribution {
    Distribution::new(&(1..=6).map(|o| (o, q(1, 6))).collect::<Vec<_>>()).unwrap()
}
fn faces() -> BTreeMap<u32, Rational> {
    (1..=6).map(|o| (o, q(o as i64, 1))).collect()
}
fn pr(d: &Distribution, s: &[u32]) -> Rational {
    d.probability(s).unwrap().value().clone()
}

#[test]
fn v01_malformed_rational_rejected() {
    assert_eq!(
        Distribution::new(&[(0, raw(1, 0))]),
        Err(E::MalformedRational)
    );
    assert_eq!(
        Distribution::new(&[(0, raw(0, 0))]),
        Err(E::MalformedRational)
    );
    let d = die();
    let mut f = faces();
    f.insert(3, raw(1, 0));
    assert_eq!(
        d.expectation(&f, &q(0, 1), &q(6, 1)),
        Err(E::MalformedRational)
    );
    assert_eq!(
        d.variance(&f, &q(0, 1), &q(6, 1)),
        Err(E::MalformedRational)
    );
    assert_eq!(
        d.expectation(&faces(), &q(0, 1), &raw(6, 0)),
        Err(E::MalformedRational)
    );
    assert_eq!(
        d.expectation(&faces(), &raw(1, 0), &q(6, 1)),
        Err(E::MalformedRational)
    );
}
#[test]
fn v02_canonical_representation() {
    let d = Distribution::new(&[(0, raw(2, 4)), (1, raw(-1, -2))]).unwrap();
    for o in [0, 1] {
        let w = d.weight(o).unwrap();
        assert_eq!((w.numer().clone(), w.denom().clone()), (1.into(), 2.into()));
    }
    assert_eq!(
        Distribution::new(&[(0, raw(3, -2)), (1, raw(5, 2))]),
        Err(E::NegativeWeight(0))
    );
    assert_eq!(
        die().expectation(&faces(), &raw(-2, -2), &raw(12, 2)),
        Ok(q(7, 2))
    );
    assert_eq!(
        die().expectation(&faces(), &raw(-6, -1), &raw(1, -1)),
        Err(E::InvalidBounds)
    );
}
#[test]
fn v03_exact_variance() {
    assert_eq!(die().variance(&faces(), &q(1, 1), &q(6, 1)), Ok(q(35, 12)));
    let b = Distribution::new(&[(0, q(1, 4)), (1, q(3, 4))]).unwrap();
    let f: BTreeMap<u32, Rational> = [(0, q(0, 1)), (1, q(1, 1))].into_iter().collect();
    assert_eq!(b.variance(&f, &q(0, 1), &q(1, 1)), Ok(q(3, 16)));
}
#[test]
fn v04_zero_variance_for_constant() {
    let c: BTreeMap<u32, Rational> = (1..=6).map(|o| (o, q(5, 2))).collect();
    assert_eq!(die().variance(&c, &q(0, 1), &q(3, 1)), Ok(q(0, 1)));
}
#[test]
fn v05_conditional_distribution_normalized() {
    let c = die().conditional_distribution(&[4, 5, 6]).unwrap();
    assert_eq!(c.support(), vec![4, 5, 6]);
    assert_eq!(pr(&c, &[4]), q(1, 3));
    assert_eq!(pr(&c, &c.support()), q(1, 1));
    let d = Distribution::new(&[(0, q(1, 2)), (1, q(1, 2)), (2, q(0, 1))]).unwrap();
    assert_eq!(
        d.conditional_distribution(&[1, 2]).unwrap().weight(1),
        Ok(&q(1, 1))
    );
}
#[test]
fn v06_zero_mass_condition_rejected() {
    let d = Distribution::new(&[(0, q(1, 1)), (1, q(0, 1))]).unwrap();
    assert_eq!(d.conditional_distribution(&[1]), Err(E::ZeroMassCondition));
    assert_eq!(d.conditional_distribution(&[]), Err(E::ZeroMassCondition));
}
#[test]
fn v07_exact_marginal_many_to_one() {
    let parity: Vec<(u32, u32)> = (1..=6).map(|o| (o, o % 2)).collect();
    let m = die().marginal(&parity).unwrap();
    assert_eq!(m.support(), vec![0, 1]);
    assert_eq!(m.weight(0), Ok(&q(1, 2)));
    let low_high: Vec<(u32, u32)> = (1..=6).map(|o| (o, u32::from(o > 4))).collect();
    let m2 = die().marginal(&low_high).unwrap();
    assert_eq!(
        (m2.weight(0).unwrap().clone(), m2.weight(1).unwrap().clone()),
        (q(2, 3), q(1, 3))
    );
}
#[test]
fn v08_missing_and_invalid_mappings() {
    let d = die();
    let mut m: Vec<(u32, u32)> = (1..=5).map(|o| (o, 0)).collect();
    assert_eq!(d.marginal(&m), Err(E::MissingMapping(6)));
    m.push((9, 0));
    assert_eq!(d.marginal(&m), Err(E::UnknownOutcome(9)));
    let mut m: Vec<(u32, u32)> = (1..=6).map(|o| (o, 0)).collect();
    m.push((3, 1));
    assert_eq!(d.marginal(&m), Err(E::InconsistentMapping(3)));
    m.pop();
    m.push((3, 0));
    assert_eq!(d.marginal(&m), Err(E::DuplicateOutcome(3)));
}
#[test]
fn v09_deterministic_results() {
    let a: Vec<(u32, u32)> = (1..=6).map(|o| (o, o % 3)).collect();
    let b: Vec<(u32, u32)> = a.iter().rev().copied().collect();
    assert_eq!(die().marginal(&a), die().marginal(&b));
    assert_eq!(
        die().variance(&faces(), &q(1, 1), &q(6, 1)),
        die().variance(&faces(), &q(1, 1), &q(6, 1))
    );
}
#[test]
fn v10_mass_preserved() {
    let d = Distribution::new(&[(0, q(1, 5)), (1, q(3, 10)), (2, q(1, 10)), (3, q(2, 5))]).unwrap();
    let m = d.marginal(&[(0, 7), (1, 8), (2, 7), (3, 8)]).unwrap();
    assert_eq!(pr(&m, &[7]), pr(&d, &[0, 2]));
    assert_eq!(pr(&m, &m.support()), q(1, 1));
    let c = d.conditional_distribution(&[1, 3]).unwrap();
    assert_eq!(pr(&c, &c.support()), q(1, 1));
    assert_eq!(pr(&c, &[1]), q(3, 7));
}
#[test]
fn v11_support_semantics() {
    let d = Distribution::new(&[(0, q(1, 1)), (1, q(0, 1))]).unwrap();
    assert_eq!(d.support(), vec![0, 1]);
    assert_eq!(d.positive_support(), vec![0]);
}
