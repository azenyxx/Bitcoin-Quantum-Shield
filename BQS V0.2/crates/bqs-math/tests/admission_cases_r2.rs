//! CP10.7.1 targeted closure R2: seed-admission reference cases s06, s07, s08.
//! C++ Result::conflict maps to Fault::Conflict; Result::invalid maps to Fault::Domain.
use bqs_math::{
    admission::{Fault, Outcome, Registry},
    domain::{GenerationId, LeafOccurrence},
};
fn g(i: u128) -> GenerationId {
    GenerationId::try_from(i).unwrap()
}
fn o(i: u128) -> LeafOccurrence {
    LeafOccurrence::try_from(i).unwrap()
}
#[test]
fn s06_s07_s08_conflict_and_invalid_seed() {
    let mut r = Registry::new(4, 2).unwrap();
    assert!(matches!(
        r.admit(g(1), o(1), true, &[0, 2]),
        Ok(Outcome::Accepted(_))
    ));
    assert_eq!(r.admit(g(2), o(1), true, &[0, 2]), Err(Fault::Conflict));
    assert_eq!(r.admit(g(1), o(2), true, &[0, 2]), Err(Fault::Conflict));
    assert_eq!(r.admit(g(2), o(2), true, &[4, 0]), Err(Fault::Domain));
}
