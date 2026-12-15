//! Full conformance against the unmodified C2-EXP-1 vector file (SHA-256 ed338105…288b79).
use bqs_c2_exp1::vectors::{Outcome, evaluate, read};
use std::collections::BTreeMap;

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/c2-exp-1.vec");

fn fixture() -> String {
    std::fs::read_to_string(FIXTURE).expect("fixture present in consolidated tree")
}

#[test]
fn fixture_full_conformance() {
    let text = fixture();
    assert_eq!(text.len(), 149_053);
    let recs = read(&text).expect("well-formed BQS-C2-VEC/1");
    assert_eq!(recs.len(), 40);
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for x in evaluate(&recs) {
        assert_eq!(x.outcome, Outcome::Pass, "{} {}: {}", x.kind, x.id, x.note);
        *by.entry(x.kind).or_default() += 1;
    }
    let want: BTreeMap<String, usize> = [
        ("count", 1),
        ("hash", 6),
        ("rank", 10),
        ("rank-reject", 1),
        ("size", 1),
        ("witness", 3),
        ("witness-reject", 18),
    ]
    .iter()
    .map(|(k, n)| (k.to_string(), *n))
    .collect();
    assert_eq!(by, want);
}

#[test]
fn whitespace_convention() {
    let h = "format BQS-C2-VEC/1\nconventions C2-EXP-1\n";
    assert_eq!(read(&format!("{h}# comment\n")).unwrap().len(), 0);
    assert!(read(&format!("{h}\n")).is_err(), "blank line");
    assert!(
        read("format BQS-C2-VEC/1\r\nconventions C2-EXP-1\n").is_err(),
        "CR"
    );
    assert!(
        read("format BQS-C2-VEC/1\nconventions C2-EXP-1").is_err(),
        "missing final LF"
    );
    assert!(
        read(&format!("# c\n{h}")).is_err(),
        "header not on lines 1-2"
    );
    assert!(
        read(&format!("{h}kind a\nkind b\nend\n")).is_err(),
        "repeated key"
    );
    assert!(read(&format!("{h}kind count\n")).is_err(), "unterminated");
    let text = fixture();
    let blank = text.replacen("conventions C2-EXP-1\n", "conventions C2-EXP-1\n\n", 1);
    assert!(read(&blank).is_err(), "fixture with inserted blank line");
}
