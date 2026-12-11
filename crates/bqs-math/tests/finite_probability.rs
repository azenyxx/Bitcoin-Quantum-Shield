//! CP12.1 regression tests for exact finite distributions (synthetic examples only).
use bqs_math::finite_probability::{Distribution, DistributionError as E};
use bqs_math::math::Rational;
use std::collections::BTreeMap;

fn q(n: i64, d: i64) -> Rational {
    Rational::new(n.into(), d.into())
}
fn die() -> Distribution {
    Distribution::new(&(1..=6).map(|o| (o, q(1, 6))).collect::<Vec<_>>()).unwrap()
}
fn pr(d: &Distribution, s: &[u32]) -> Rational {
    d.probability(s).unwrap().value().clone()
}

#[test]
fn t01_valid_distribution() {
    let d = Distribution::new(&[(0, q(1, 2)), (1, q(1, 3)), (2, q(1, 6))]).unwrap();
    assert_eq!(d.support(), vec![0, 1, 2]);
    assert_eq!(d.weight(1).unwrap(), &q(1, 3));
}
#[test]
fn t02_invalid_total_mass() {
    assert_eq!(
        Distribution::new(&[(0, q(1, 2)), (1, q(1, 3))]),
        Err(E::NotNormalized)
    );
    assert_eq!(
        Distribution::new(&[(0, q(2, 3)), (1, q(2, 3))]),
        Err(E::NotNormalized)
    );
}
#[test]
fn t03_negative_weight() {
    assert_eq!(
        Distribution::new(&[(0, q(3, 2)), (1, q(-1, 2))]),
        Err(E::NegativeWeight(1))
    );
}
#[test]
fn t04_empty_distribution() {
    assert_eq!(Distribution::new(&[]), Err(E::Empty));
    assert_eq!(Distribution::from_counts(&[]), Err(E::Empty));
}
#[test]
fn t05_zero_weight_outcomes() {
    let d = Distribution::new(&[(0, q(1, 1)), (1, q(0, 1))]).unwrap();
    assert_eq!(pr(&d, &[1]), q(0, 1));
    assert_eq!(d.conditional(&[0], &[1]), Err(E::ZeroMassCondition));
}
#[test]
fn t06_full_and_empty_subsets() {
    let d = die();
    assert_eq!(pr(&d, &[]), q(0, 1));
    assert_eq!(pr(&d, &d.support()), q(1, 1));
}
#[test]
fn t07_repeated_or_invalid_identifiers() {
    assert_eq!(
        Distribution::new(&[(0, q(1, 2)), (0, q(1, 2))]),
        Err(E::DuplicateOutcome(0))
    );
    let d = die();
    assert_eq!(d.probability(&[2, 2]), Err(E::DuplicateOutcome(2)));
    assert_eq!(d.probability(&[9]), Err(E::UnknownOutcome(9)));
    assert_eq!(d.weight(0), Err(E::UnknownOutcome(0)));
}
#[test]
fn t08_exact_probabilities() {
    let d = die();
    assert_eq!(pr(&d, &[2, 4, 6]), q(1, 2));
    assert_eq!(pr(&d, &[1, 2, 3, 4]), q(2, 3));
}
#[test]
fn t09_conditional_probability() {
    let d = die();
    assert_eq!(
        d.conditional(&[2, 4, 6], &[4, 5, 6]).unwrap().value(),
        &q(2, 3)
    );
    assert_eq!(d.conditional(&[1], &[1, 2]).unwrap().value(), &q(1, 2));
}
#[test]
fn t10_zero_mass_conditioning_rejected() {
    assert_eq!(die().conditional(&[1], &[]), Err(E::ZeroMassCondition));
}
#[test]
fn t11_exact_expectation_and_rejections() {
    let d = die();
    let f: BTreeMap<u32, Rational> = (1..=6).map(|o| (o, q(o as i64, 1))).collect();
    assert_eq!(d.expectation(&f, &q(1, 1), &q(6, 1)), Ok(q(7, 2)));
    let mut missing = f.clone();
    missing.remove(&3);
    assert_eq!(
        d.expectation(&missing, &q(1, 1), &q(6, 1)),
        Err(E::MissingValue(3))
    );
    assert_eq!(
        d.expectation(&f, &q(1, 1), &q(5, 1)),
        Err(E::ValueOutOfBounds(6))
    );
    assert_eq!(d.expectation(&f, &q(6, 1), &q(1, 1)), Err(E::InvalidBounds));
    let mut extra = f.clone();
    extra.insert(9, q(0, 1));
    assert_eq!(
        d.expectation(&extra, &q(0, 1), &q(6, 1)),
        Err(E::UnknownOutcome(9))
    );
}
#[test]
fn t12_overflow_handling() {
    assert_eq!(
        Distribution::from_counts(&[(0, u64::MAX), (1, 1)]),
        Err(E::Overflow)
    );
    assert_eq!(
        Distribution::from_counts(&[(0, 0), (1, 0)]),
        Err(E::NotNormalized)
    );
    let d = Distribution::from_counts(&[(0, u64::MAX), (1, 0)]).unwrap();
    assert_eq!(pr(&d, &[0]), q(1, 1));
    let c = Distribution::from_counts(&[(0, 1), (1, 3)]).unwrap();
    assert_eq!(c.weight(1).unwrap(), &q(3, 4));
}
#[test]
fn t13_deterministic_results() {
    let a = Distribution::new(&[(2, q(1, 6)), (0, q(1, 2)), (1, q(1, 3))]).unwrap();
    let b = Distribution::new(&[(0, q(1, 2)), (1, q(1, 3)), (2, q(1, 6))]).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.conditional(&[0], &[0, 2]), b.conditional(&[0], &[0, 2]));
}
#[test]
fn t14_complement_identity() {
    let d = die();
    for s in [vec![], vec![1], vec![2, 4, 6], d.support()] {
        let c = d.complement(&s).unwrap();
        assert_eq!(pr(&d, &s) + pr(&d, &c), q(1, 1));
    }
    assert!(d.complement(&d.support()).unwrap().is_empty());
}
#[test]
fn t15_disjoint_additivity() {
    let d = Distribution::new(&[(0, q(1, 5)), (1, q(3, 10)), (2, q(1, 10)), (3, q(2, 5))]).unwrap();
    assert_eq!(pr(&d, &[0, 2, 3]), pr(&d, &[0]) + pr(&d, &[2, 3]));
    assert_eq!(pr(&d, &[0, 2, 3]), q(7, 10));
}
