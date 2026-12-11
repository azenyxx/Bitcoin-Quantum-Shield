//! CP12.3 regression tests for exact joint distributions (synthetic examples only).
use bqs_math::finite_probability::{Distribution, DistributionError as DE};
use bqs_math::joint_probability::{Joint, JointError as E};
use bqs_math::math::Rational;
use std::collections::BTreeMap;

fn q(n: i64, d: i64) -> Rational {
    Rational::new(n.into(), d.into())
}
fn raw(n: i64, d: i64) -> Rational {
    Rational::new_raw(n.into(), d.into())
}
fn id(vals: &[(u32, i64)]) -> BTreeMap<u32, Rational> {
    vals.iter().map(|(o, v)| (*o, q(*v, 1))).collect()
}
/// Dependent table: P(0,0)=1/2, P(0,1)=1/6, P(1,1)=1/3; cell (1,0) absent.
fn dep() -> Joint {
    Joint::new(&[(0, 0, q(1, 2)), (0, 1, q(1, 6)), (1, 1, q(1, 3))]).unwrap()
}
fn total(d: &Distribution) -> Rational {
    d.probability(&d.support()).unwrap().value().clone()
}

#[test]
fn j01_valid_joint() {
    let j = Joint::new(&[
        (0, 0, q(1, 4)),
        (0, 1, q(1, 4)),
        (1, 0, q(1, 4)),
        (1, 1, q(1, 4)),
    ])
    .unwrap();
    assert_eq!((j.x_support(), j.y_support()), (vec![0, 1], vec![0, 1]));
    assert_eq!(j.weight(1, 0), Ok(q(1, 4)));
}
#[test]
fn j02_invalid_normalization() {
    assert_eq!(
        Joint::new(&[(0, 0, q(1, 2)), (1, 1, q(1, 4))]),
        Err(E::NotNormalized)
    );
}
#[test]
fn j03_empty() {
    assert_eq!(Joint::new(&[]), Err(E::Empty));
}
#[test]
fn j04_duplicate_pair() {
    assert_eq!(
        Joint::new(&[(0, 1, q(1, 2)), (0, 1, q(1, 2))]),
        Err(E::DuplicatePair(0, 1))
    );
}
#[test]
fn j05_malformed_and_canonical_rationals() {
    assert_eq!(
        Joint::new(&[(0, 0, raw(1, 0))]),
        Err(E::Distribution(DE::MalformedRational))
    );
    let j = Joint::new(&[(0, 0, raw(2, 8)), (1, 1, raw(-3, -4))]).unwrap();
    let w = j.weight(0, 0).unwrap();
    assert_eq!((w.numer().clone(), w.denom().clone()), (1.into(), 4.into()));
}
#[test]
fn j06_negative_weight() {
    assert_eq!(
        Joint::new(&[(0, 0, q(-1, 2)), (1, 1, q(3, 2))]),
        Err(E::NegativeWeight(0, 0))
    );
}
#[test]
fn j07_exact_marginals() {
    let (mx, my) = (dep().marginal_x().unwrap(), dep().marginal_y().unwrap());
    assert_eq!((mx.weight(0), mx.weight(1)), (Ok(&q(2, 3)), Ok(&q(1, 3))));
    assert_eq!((my.weight(0), my.weight(1)), (Ok(&q(1, 2)), Ok(&q(1, 2))));
    assert_eq!((total(&mx), total(&my)), (q(1, 1), q(1, 1)));
}
#[test]
fn j08_missing_cells_and_unknown_values() {
    assert_eq!(dep().weight(1, 0), Ok(q(0, 1)));
    assert_eq!(dep().weight(5, 0), Err(E::UnknownX(5)));
    assert_eq!(dep().weight(0, 9), Err(E::UnknownY(9)));
}
#[test]
fn j09_zero_mass_condition() {
    let j = Joint::new(&[(0, 0, q(1, 1)), (1, 0, q(0, 1))]).unwrap();
    assert_eq!(j.conditional_y_given_x(1), Err(E::ZeroMassCondition));
    assert_eq!(j.conditional_y_given_x(7), Err(E::UnknownX(7)));
    assert_eq!(j.conditional_x_given_y(7), Err(E::UnknownY(7)));
}
#[test]
fn j10_exact_conditionals_normalized() {
    let y0 = dep().conditional_y_given_x(0).unwrap();
    assert_eq!((y0.weight(0), y0.weight(1)), (Ok(&q(3, 4)), Ok(&q(1, 4))));
    let x1 = dep().conditional_x_given_y(1).unwrap();
    assert_eq!((x1.weight(0), x1.weight(1)), (Ok(&q(1, 3)), Ok(&q(2, 3))));
    assert_eq!((total(&y0), total(&x1)), (q(1, 1), q(1, 1)));
}
#[test]
fn j11_independent_die_and_coin() {
    let cells: Vec<_> = (1..=6)
        .flat_map(|x| [(x, 0, q(1, 12)), (x, 1, q(1, 12))])
        .collect();
    let j = Joint::new(&cells).unwrap();
    assert!(j.is_independent());
    let face: BTreeMap<u32, Rational> = (1..=6).map(|o| (o, q(o as i64, 1))).collect();
    let cov = j.covariance(
        &face,
        (&q(1, 1), &q(6, 1)),
        &id(&[(0, 0), (1, 1)]),
        (&q(0, 1), &q(1, 1)),
    );
    assert_eq!(cov, Ok(q(0, 1)));
}
#[test]
fn j12_dependent() {
    assert!(!dep().is_independent());
    assert!(!Joint::new(&[(0, 0, q(1, 2)), (1, 1, q(1, 2))])
        .unwrap()
        .is_independent());
}
#[test]
fn j13_exact_covariance() {
    let i = id(&[(0, 0), (1, 1)]);
    let b = (&q(0, 1), &q(1, 1));
    let same = Joint::new(&[(0, 0, q(1, 2)), (1, 1, q(1, 2))]).unwrap();
    assert_eq!(same.covariance(&i, b, &i, b), Ok(q(1, 4)));
    assert_eq!(dep().covariance(&i, b, &i, b), Ok(q(1, 6)));
}
#[test]
fn j14_law_of_total_expectation() {
    let g = id(&[(0, 0), (1, 1)]);
    let (lo, hi) = (q(0, 1), q(1, 1));
    let direct = dep()
        .marginal_y()
        .unwrap()
        .expectation(&g, &lo, &hi)
        .unwrap();
    let mx = dep().marginal_x().unwrap();
    let mut iterated = q(0, 1);
    for x in dep().x_support() {
        let c = dep().conditional_y_given_x(x).unwrap();
        iterated += mx.weight(x).unwrap() * c.expectation(&g, &lo, &hi).unwrap();
    }
    assert_eq!((direct.clone(), iterated), (q(1, 2), q(1, 2)));
}
#[test]
fn j15_zero_covariance_with_dependence() {
    // X uniform on encoded values {-1, 0, 1}; Y = X².
    let j = Joint::new(&[(0, 1, q(1, 3)), (1, 0, q(1, 3)), (2, 1, q(1, 3))]).unwrap();
    let f = id(&[(0, -1), (1, 0), (2, 1)]);
    let g = id(&[(0, 0), (1, 1)]);
    assert_eq!(
        j.covariance(&f, (&q(-1, 1), &q(1, 1)), &g, (&q(0, 1), &q(1, 1))),
        Ok(q(0, 1))
    );
    assert!(!j.is_independent());
}
#[test]
fn j16_deterministic_ordering() {
    let a = Joint::new(&[(1, 1, q(1, 3)), (0, 0, q(1, 2)), (0, 1, q(1, 6))]).unwrap();
    assert_eq!(a, dep());
    assert_eq!((a.x_support(), a.y_support()), (vec![0, 1], vec![0, 1]));
}
#[test]
fn s01_variance_independent_constructions() {
    // SUP-12.2-02: two independently built equivalent distributions, explicit expected value.
    let a = Distribution::new(&(1..=6).map(|o| (o, q(1, 6))).collect::<Vec<_>>()).unwrap();
    let b = Distribution::from_counts(&(1..=6).map(|o| (o, 7)).collect::<Vec<_>>()).unwrap();
    let face: BTreeMap<u32, Rational> = (1..=6).map(|o| (o, q(o as i64, 1))).collect();
    assert_eq!(a.variance(&face, &q(1, 1), &q(6, 1)), Ok(q(35, 12)));
    assert_eq!(b.variance(&face, &q(1, 1), &q(6, 1)), Ok(q(35, 12)));
}
