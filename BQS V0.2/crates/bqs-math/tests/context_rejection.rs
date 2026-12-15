//! RUST-05: explicit coverage that `compose` rejects incompatible contexts
//! (differing experiment identifier, budget, or resource unit).
use bqs_math::evidence::{Bound, Context, Operation, Status, Unit, Value};
use bqs_math::math::{ratio, Probability};
use bqs_math::Error;
use num_bigint::BigUint;
use std::collections::BTreeSet;

fn known(n: i128, d: i128) -> Value {
    Value::Known(Probability::new(ratio(n.into(), d.into()).unwrap()).unwrap())
}
fn bound(experiment: &str, unit: Unit, budget: u64) -> Bound {
    let context = Context {
        experiment: experiment.into(),
        unit,
        budget: BigUint::from(budget),
    };
    Bound::new(
        context,
        known(1, 4),
        Status::Established,
        "fixture",
        BTreeSet::new(),
    )
    .unwrap()
}

#[test]
fn differing_experiment_rejected() {
    let a = bound("exp-a", Unit::OracleQueries, 1);
    let b = bound("exp-b", Unit::OracleQueries, 1);
    assert_eq!(
        a.compose(&b, Operation::Union, "p").unwrap_err(),
        Error::Context
    );
}

#[test]
fn differing_budget_rejected() {
    let a = bound("exp", Unit::OracleQueries, 1);
    let b = bound("exp", Unit::OracleQueries, 2);
    assert_eq!(
        a.compose(&b, Operation::Union, "p").unwrap_err(),
        Error::Context
    );
}

#[test]
fn differing_unit_rejected() {
    let a = bound("exp", Unit::OracleQueries, 1);
    let b = bound("exp", Unit::SigningRequests, 1);
    assert_eq!(
        a.compose(&b, Operation::Union, "p").unwrap_err(),
        Error::Context
    );
}

#[test]
fn matching_context_composes() {
    let a = bound("exp", Unit::OracleQueries, 1);
    let b = bound("exp", Unit::OracleQueries, 1);
    assert!(a.compose(&b, Operation::Union, "p").is_ok());
}
