//! CP10.7.1/7.2 targeted closure R2: arithmetic regressions through existing interfaces only.
use bqs_math::{admission::completion, math::*};
use num_bigint::{BigInt, BigUint};

fn p(n: i64, d: BigInt) -> Probability {
    Probability::new(ratio(BigInt::from(n), d).unwrap()).unwrap()
}

#[test]
fn b01_budget_unit_strictly_between_zero_and_six_e_minus_seven() {
    let u = p(59_865_457_394_299, BigInt::from(10u8).pow(20));
    let zero = ratio(BigInt::from(0), BigInt::from(1)).unwrap();
    let bound = ratio(BigInt::from(6), BigInt::from(10u8).pow(7)).unwrap();
    assert!(u.value() > &zero);
    assert!(u.value() < &bound);
}

#[test]
fn b08_hybrid_strictly_increasing_in_b_with_zero_outer() {
    let outer = p(0, BigInt::from(1));
    let a = p(1, BigInt::from(4));
    let q = BigUint::from(1u8) << 128;
    let low = hybrid(&outer, &a, &p(1, BigInt::from(8)), &q);
    let high = hybrid(&outer, &a, &p(1, BigInt::from(4)), &q);
    assert!(high > low);
}

#[test]
fn s10_completion_degenerate_cases_equal_one() {
    let one = ratio(BigInt::from(1), BigInt::from(1)).unwrap();
    assert_eq!(completion(4, 0, 2).unwrap().value(), &one);
    assert_eq!(completion(1, 1, 1).unwrap().value(), &one);
}
