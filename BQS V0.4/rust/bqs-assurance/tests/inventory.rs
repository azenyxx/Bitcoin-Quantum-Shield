//! ASSURANCE-004 inventory tests. Deterministic synthetic metadata only.
use bqs_assurance::inventory::*;

const INVENTORY: &str = include_str!("data/evidence-inventory.normalized");

fn art(id: &str, path: &str, version: &str) -> Artifact {
    Artifact {
        id: id.into(),
        source_archive: "SYNTH-001".into(),
        path: path.into(),
        sha256: "ab".repeat(32),
        version: version.into(),
        supersedes: None,
        depends_on: Vec::new(),
    }
}

#[test]
fn shipped_inventory_parses_and_validates_cleanly() {
    let items = parse_inventory_normalized(INVENTORY).expect("well-formed export");
    assert!(!items.is_empty());
    assert_eq!(validate_inventory(&items), vec![]);
    assert!(items
        .iter()
        .any(|a| a.path == "CANONICAL-ASSURANCE-REGISTER.json"));
}

#[test]
fn valid_synthetic_inventory_is_clean() {
    let mut b = art("S:b", "b.md", "V1.1");
    b.sha256 = "cd".repeat(32);
    b.supersedes = Some("S:a".into());
    b.depends_on = vec!["S:a".into()];
    assert_eq!(validate_inventory(&[art("S:a", "a.md", "V1.0"), b]), vec![]);
}

#[test]
fn duplicate_artifacts_detected() {
    let found = validate_inventory(&[art("X", "a.md", "1"), art("X", "b.md", "1")]);
    assert_eq!(found, vec![InventoryIssue::DuplicateArtifact("X".into())]);
}

#[test]
fn missing_source_references_detected() {
    let mut a = art("A", "a.md", "1");
    a.source_archive = String::new();
    let b = art("B", " ", "1");
    assert_eq!(
        validate_inventory(&[a, b]),
        vec![
            InventoryIssue::MissingSourceReference("A".into()),
            InventoryIssue::MissingSourceReference("B".into())
        ]
    );
}

#[test]
fn invalid_digest_metadata_detected() {
    for d in [String::new(), "AB".repeat(32), "g".repeat(64), "ab".into()] {
        let mut a = art("A", "a.md", "1");
        a.sha256 = d;
        assert_eq!(
            validate_inventory(&[a]),
            vec![InventoryIssue::InvalidDigest("A".into())]
        );
    }
}

#[test]
fn inconsistent_versions_detected() {
    let mut unknown = art("U", "u.md", "2");
    unknown.supersedes = Some("GONE".into());
    let mut same = art("N", "n.md", "1");
    same.sha256 = "ef".repeat(32);
    same.supersedes = Some("O".into());
    let twin = art("T2", "o.md", "9");
    let found = validate_inventory(&[
        art("O", "o.md", "1"),
        same,
        unknown,
        twin,
        art("E", "e.md", ""),
    ]);
    assert!(found.contains(&InventoryIssue::UnknownSupersededArtifact {
        id: "U".into(),
        target: "GONE".into()
    }));
    assert!(found
        .iter()
        .any(|i| matches!(i, InventoryIssue::InconsistentVersion { id, .. } if id == "N")));
    assert!(found
        .iter()
        .any(|i| matches!(i, InventoryIssue::InconsistentVersion { id, .. } if id == "T2")));
    assert!(found.contains(&InventoryIssue::InconsistentVersion {
        id: "E".into(),
        detail: "missing version".into()
    }));
}

#[test]
fn unresolved_dependencies_and_cycles_detected() {
    let mut a = art("a", "a.md", "1");
    a.depends_on = vec!["Z".into()];
    let mut b = art("b", "b.md", "1");
    b.depends_on = vec!["c".into()];
    let mut c = art("c", "c.md", "1");
    c.depends_on = vec!["b".into()];
    let mut d = art("d", "d.md", "1");
    d.depends_on = vec!["d".into()];
    let v = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(
        validate_inventory(&[a, b, c, d]),
        vec![
            InventoryIssue::UnresolvedDependency {
                from: "a".into(),
                to: "Z".into()
            },
            InventoryIssue::DependencyCycle(v(&["b", "c", "b"])),
            InventoryIssue::DependencyCycle(v(&["d", "d"])),
        ]
    );
}

#[test]
fn inventory_diagnostics_are_deterministic() {
    let mut x = art("x", "x.md", "1");
    x.depends_on = vec!["y".into(), "MISSING".into()];
    let mut y = art("y", "y.md", "1");
    y.depends_on = vec!["x".into()];
    let fwd = [x.clone(), y.clone(), art("x", "z.md", "1")];
    let rev = [art("x", "z.md", "1"), y, x];
    assert_eq!(
        validate_inventory(&fwd).len(),
        validate_inventory(&rev).len()
    );
    assert_eq!(validate_inventory(&fwd)[1..], validate_inventory(&rev)[1..]);
}

#[test]
fn malformed_inventory_export_rejected() {
    use InventoryFormatError::*;
    let h = "BQS-INVENTORY-NORMALIZED/1 count=1\n";
    assert_eq!(parse_inventory_normalized(""), Err(MissingHeader));
    assert!(matches!(
        parse_inventory_normalized("{}\n"),
        Err(BadHeader(_))
    ));
    assert!(matches!(
        parse_inventory_normalized(&format!("{h}ARTIFACT\tx\n")),
        Err(BadLine { line: 2, .. })
    ));
    assert_eq!(
        parse_inventory_normalized(h),
        Err(CountMismatch {
            declared: 1,
            found: 0
        })
    );
    let ok = format!("{h}ARTIFACT\tx\tS\tx.md\t{}\t1\t-\t\n", "ab".repeat(32));
    assert_eq!(parse_inventory_normalized(&ok).map(|v| v.len()), Ok(1));
}
