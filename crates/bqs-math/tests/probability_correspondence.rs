//! CP12.4 Rust fixture runner (F01–F30, shared with the independent C++ reference) and
//! SUP-12.3-02 direct regressions. Synthetic distributions only; exact canonical rationals.
use bqs_math::finite_probability::{Distribution, DistributionError as DE};
use bqs_math::joint_probability::{Joint, JointError as JE};
use bqs_math::math::{Probability, Rational};
use std::collections::BTreeMap;

fn q(n: i64, d: i64) -> Rational {
    Rational::new_raw(n.into(), d.into())
}
fn s(x: &Rational) -> String {
    format!("{}/{}", x.numer(), x.denom())
}
fn de(e: &DE) -> String {
    match e {
        DE::NotNormalized => "ERR:NotNormalized".into(),
        DE::NegativeWeight(_) => "ERR:NegativeWeight".into(),
        DE::MalformedRational => "ERR:MalformedRational".into(),
        DE::ZeroMassCondition => "ERR:ZeroMass".into(),
        DE::MissingValue(_) => "ERR:MissingValue".into(),
        DE::InvalidBounds => "ERR:InvalidBounds".into(),
        o => format!("ERR:{o:?}"),
    }
}
fn je(e: &JE) -> String {
    match e {
        JE::ZeroMassCondition => "ERR:ZeroMass".into(),
        JE::Distribution(d) => de(d),
        o => format!("ERR:{o:?}"),
    }
}
fn dist(w: &[(u32, i64, i64)]) -> Result<Distribution, DE> {
    Distribution::new(
        &w.iter()
            .map(|(o, n, d)| (*o, q(*n, *d)))
            .collect::<Vec<_>>(),
    )
}
fn joint(c: &[(u32, u32, i64, i64)]) -> Result<Joint, JE> {
    Joint::new(
        &c.iter()
            .map(|(x, y, n, d)| (*x, *y, q(*n, *d)))
            .collect::<Vec<_>>(),
    )
}
fn fun(v: &[(u32, i64, i64)]) -> BTreeMap<u32, Rational> {
    v.iter().map(|(o, n, d)| (*o, q(*n, *d))).collect()
}
fn p(r: Result<Probability, DE>) -> String {
    r.map(|x| s(x.value())).unwrap_or_else(|e| de(&e))
}
fn r(r: Result<Rational, DE>) -> String {
    r.map(|x| s(&x)).unwrap_or_else(|e| de(&e))
}
fn jr(r: Result<Rational, JE>) -> String {
    r.map(|x| s(&x)).unwrap_or_else(|e| je(&e))
}
fn w(d: Result<Distribution, DE>, o: u32) -> String {
    d.and_then(|d| d.weight(o).cloned())
        .map(|x| s(&x))
        .unwrap_or_else(|e| de(&e))
}
fn jw(d: Result<Distribution, JE>, o: u32) -> String {
    d.map(|d| s(d.weight(o).unwrap()))
        .unwrap_or_else(|e| je(&e))
}

const DIE: [(u32, i64, i64); 6] = [
    (1, 1, 6),
    (2, 1, 6),
    (3, 1, 6),
    (4, 1, 6),
    (5, 1, 6),
    (6, 1, 6),
];
const WTD: [(u32, i64, i64); 6] = [
    (1, 1, 12),
    (2, 1, 12),
    (3, 1, 6),
    (4, 1, 6),
    (5, 1, 4),
    (6, 1, 4),
];
const FACE: [(u32, i64, i64); 6] = [
    (1, 1, 1),
    (2, 2, 1),
    (3, 3, 1),
    (4, 4, 1),
    (5, 5, 1),
    (6, 6, 1),
];
const IND: [(u32, u32, i64, i64); 6] = [
    (0, 0, 1, 8),
    (0, 1, 3, 8),
    (1, 0, 1, 12),
    (1, 1, 1, 4),
    (2, 0, 1, 24),
    (2, 1, 1, 8),
];
const DEP: [(u32, u32, i64, i64); 3] = [(0, 0, 1, 2), (0, 1, 1, 6), (1, 1, 1, 3)];
const DEPZ: [(u32, u32, i64, i64); 4] = [(0, 0, 1, 2), (0, 1, 1, 6), (1, 1, 1, 3), (1, 0, 0, 1)];
const ZC: [(u32, u32, i64, i64); 3] = [(0, 1, 1, 3), (1, 0, 1, 3), (2, 1, 1, 3)];
const ID2: [(u32, i64, i64); 2] = [(0, 0, 1), (1, 1, 1)];

fn math_equivalent(a: &Joint, b: &Joint) -> bool {
    a.x_support() == b.x_support()
        && a.y_support() == b.y_support()
        && a.x_support().iter().all(|x| {
            a.y_support()
                .iter()
                .all(|y| a.weight(*x, *y) == b.weight(*x, *y))
        })
}

fn fixtures() -> Vec<(&'static str, String)> {
    let (die, wtd, face) = (|| dist(&DIE), || dist(&WTD), fun(&FACE));
    let (one, six, zero, two) = (q(1, 1), q(6, 1), q(0, 1), q(2, 1));
    let id2 = fun(&ID2);
    let id3 = fun(&[(0, 0, 1), (1, 1, 1), (2, 2, 1)]);
    let mut missing = face.clone();
    missing.remove(&3);
    let mut badg = id2.clone();
    badg.insert(1, q(1, 0));
    let b = |x: bool| x.to_string();
    vec![
        ("F01", p(die().and_then(|d| d.probability(&[2, 4, 6])))),
        ("F02", p(wtd().and_then(|d| d.probability(&[1, 2, 3])))),
        (
            "F03",
            p(die().and_then(|d| d.conditional(&[1, 2, 3, 4], &[2, 4, 6]))),
        ),
        ("F04", p(wtd().and_then(|d| d.conditional(&[6], &[5, 6])))),
        (
            "F05",
            r(die().and_then(|d| d.expectation(&face, &one, &six))),
        ),
        (
            "F06",
            r(wtd().and_then(|d| d.expectation(&face, &one, &six))),
        ),
        ("F07", r(die().and_then(|d| d.variance(&face, &one, &six)))),
        ("F08", r(wtd().and_then(|d| d.variance(&face, &one, &six)))),
        (
            "F09",
            w(
                wtd().and_then(|d| d.marginal(&[(1, 0), (2, 0), (3, 0), (4, 1), (5, 1), (6, 1)])),
                1,
            ),
        ),
        (
            "F10",
            w(
                wtd().and_then(|d| d.conditional_distribution(&[4, 5, 6])),
                6,
            ),
        ),
        ("F11", b(joint(&IND).unwrap().is_independent())),
        ("F12", jw(joint(&IND).and_then(|j| j.marginal_x()), 1)),
        (
            "F13",
            jr(joint(&IND).and_then(|j| j.covariance(&id3, (&zero, &two), &id2, (&zero, &one)))),
        ),
        ("F14", b(joint(&DEP).unwrap().is_independent())),
        (
            "F15",
            jr(joint(&DEP).and_then(|j| j.covariance(&id2, (&zero, &one), &id2, (&zero, &one)))),
        ),
        (
            "F16",
            jw(joint(&DEP).and_then(|j| j.conditional_y_given_x(0)), 0),
        ),
        (
            "F17",
            jw(joint(&DEP).and_then(|j| j.conditional_x_given_y(1)), 1),
        ),
        (
            "F18",
            jr(joint(&ZC).and_then(|j| {
                j.covariance(
                    &fun(&[(0, -1, 1), (1, 0, 1), (2, 1, 1)]),
                    (&q(-1, 1), &one),
                    &id2,
                    (&zero, &one),
                )
            })),
        ),
        ("F19", b(joint(&ZC).unwrap().is_independent())),
        (
            "F20",
            format!(
                "sparse={} explicit={}",
                jw(joint(&DEP).and_then(|j| j.marginal_y()), 0),
                jw(joint(&DEPZ).and_then(|j| j.marginal_y()), 0)
            ),
        ),
        ("F21", {
            let (a, z) = (joint(&DEP).unwrap(), joint(&DEPZ).unwrap());
            format!(
                "struct_equal={} math_equivalent={}",
                a == z,
                math_equivalent(&a, &z)
            )
        }),
        ("F22", w(dist(&[(0, 1, 2), (1, 1, 3)]), 0)),
        ("F23", w(dist(&[(0, 1, 0), (1, 1, 1)]), 0)),
        ("F24", w(dist(&[(0, -1, 2), (1, 3, 2)]), 0)),
        (
            "F25",
            p(dist(&[(0, 1, 1), (1, 0, 1)]).and_then(|d| d.conditional(&[1], &[1]))),
        ),
        (
            "F26",
            jw(
                joint(&[(0, 0, 1, 1), (0, 1, 0, 1)]).and_then(|j| j.conditional_x_given_y(1)),
                0,
            ),
        ),
        (
            "F27",
            r(die().and_then(|d| d.expectation(&missing, &one, &six))),
        ),
        (
            "F28",
            r(die().and_then(|d| d.expectation(&face, &six, &one))),
        ),
        ("F29", w(dist(&[(0, 2, 4), (1, -1, -2)]), 0)),
        (
            "F30",
            jr(joint(&DEP).and_then(|j| j.covariance(&id2, (&zero, &one), &badg, (&zero, &one)))),
        ),
    ]
}

#[test]
fn fixtures_match_hand_derived_values() {
    let expected = [
        "1/2",
        "1/3",
        "2/3",
        "1/2",
        "7/2",
        "25/6",
        "35/12",
        "89/36",
        "2/3",
        "3/8",
        "true",
        "1/3",
        "0/1",
        "false",
        "1/6",
        "3/4",
        "2/3",
        "0/1",
        "false",
        "sparse=1/2 explicit=1/2",
        "struct_equal=false math_equivalent=true",
        "ERR:NotNormalized",
        "ERR:MalformedRational",
        "ERR:NegativeWeight",
        "ERR:ZeroMass",
        "ERR:ZeroMass",
        "ERR:MissingValue",
        "ERR:InvalidBounds",
        "1/2",
        "ERR:MalformedRational",
    ];
    let got = fixtures();
    assert_eq!(got.len(), expected.len());
    for ((id, v), e) in got.iter().zip(expected) {
        println!("FIXTURE {id} {v}");
        assert_eq!(v, e, "{id}");
    }
}
#[test]
fn sup_12_3_02_covariance_malformed_value() {
    let bad = fun(&[(0, 0, 1), (1, 1, 0)]);
    let (z, o) = (q(0, 1), q(1, 1));
    assert_eq!(
        joint(&DEP)
            .unwrap()
            .covariance(&bad, (&z, &o), &fun(&ID2), (&z, &o)),
        Err(JE::Distribution(DE::MalformedRational))
    );
}
#[test]
fn sup_12_3_02_covariance_invalid_bounds() {
    let (z, o) = (q(0, 1), q(1, 1));
    assert_eq!(
        joint(&DEP)
            .unwrap()
            .covariance(&fun(&ID2), (&o, &z), &fun(&ID2), (&z, &o)),
        Err(JE::Distribution(DE::InvalidBounds))
    );
}
#[test]
fn sup_12_3_02_covariance_missing_value() {
    let (z, o) = (q(0, 1), q(1, 1));
    assert_eq!(
        joint(&DEP)
            .unwrap()
            .covariance(&fun(&[(0, 0, 1)]), (&z, &o), &fun(&ID2), (&z, &o)),
        Err(JE::Distribution(DE::MissingValue(1)))
    );
}
#[test]
fn sup_12_3_02_zero_mass_y_condition() {
    let j = joint(&[(0, 0, 1, 1), (0, 1, 0, 1)]).unwrap();
    assert_eq!(j.conditional_x_given_y(1), Err(JE::ZeroMassCondition));
    assert_eq!(j.conditional_x_given_y(0).unwrap().weight(0), Ok(&q(1, 1)));
}
#[test]
fn sup_12_3_03_structural_vs_mathematical_equality() {
    let (a, z) = (joint(&DEP).unwrap(), joint(&DEPZ).unwrap());
    assert_ne!(a, z);
    assert!(math_equivalent(&a, &z));
}
