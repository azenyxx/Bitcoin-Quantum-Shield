//! Deterministic synthetic tests. No cryptography, I/O, clock or randomness.
use bqs_assurance::*;

fn src() -> SourceRef {
    SourceRef {
        locator: "synthetic/source.md".into(),
        sha256: "ab".repeat(32),
    }
}
fn ev(id: &str, class: EvidenceClass) -> Evidence {
    Evidence {
        id: id.into(),
        class,
        statement: "synthetic".into(),
        source: src(),
    }
}
fn ob(id: &str, kind: ObligationKind, deps: &[&str]) -> Obligation {
    Obligation {
        id: id.into(),
        kind,
        status: ObligationStatus::Open,
        text: format!("synthetic obligation {id}"),
        depends_on: deps.iter().map(|s| s.to_string()).collect(),
        evidence: vec![],
        reviewer_acceptance: None,
    }
}
fn reg(obligations: Vec<Obligation>) -> Register {
    Register {
        obligations,
        clauses: vec![],
    }
}
fn clause(
    id: &str,
    class: ClauseClass,
    sources: Vec<SourceRef>,
    approved: Option<&str>,
) -> SpecClause {
    SpecClause {
        id: id.into(),
        component: "C2-INST-1".into(),
        class,
        text: "synthetic clause".into(),
        sources,
        approved_by: approved.map(String::from),
    }
}
use bqs_assurance::ObligationKind::{Proof, Specification};

#[test]
fn valid_synthetic_register_passes() {
    let r = reg(vec![ob("S", Specification, &[]), ob("P", Proof, &["S"])]);
    assert_eq!(r.validate(), vec![]);
    assert_eq!(r.find_cycle(), None);
}

#[test]
fn duplicate_obligation_ids_detected() {
    let r = reg(vec![ob("X", Proof, &[]), ob("X", Proof, &[])]);
    assert_eq!(
        r.validate(),
        vec![ValidationError::DuplicateObligation("X".into())]
    );
}

#[test]
fn unknown_and_self_dependencies_detected() {
    let errs = reg(vec![ob("A", Proof, &["Z", "A"])]).validate();
    assert!(errs.contains(&ValidationError::UnknownDependency {
        from: "A".into(),
        to: "Z".into()
    }));
    assert!(errs.contains(&ValidationError::SelfDependency("A".into())));
}

#[test]
fn cycle_detected_deterministically() {
    let r = reg(vec![
        ob("C", Proof, &["A"]),
        ob("A", Proof, &["B"]),
        ob("B", Proof, &["C"]),
    ]);
    let c = vec!["A".to_string(), "B".into(), "C".into(), "A".into()];
    assert_eq!(r.find_cycle(), Some(c.clone()));
    assert!(r.validate().contains(&ValidationError::Cycle(c)));
}

#[test]
fn specification_must_not_depend_on_proof() {
    let errs = reg(vec![ob("S", Specification, &["P"]), ob("P", Proof, &[])]).validate();
    assert_eq!(
        errs,
        vec![ValidationError::SpecificationDependsOnProof {
            spec: "S".into(),
            proof: "P".into()
        }]
    );
}

#[test]
fn closure_requires_established_evidence_and_reviewer() {
    let mut o = ob("X", Proof, &[]);
    o.status = ObligationStatus::Closed;
    o.evidence.push(ev("e1", EvidenceClass::Conditional));
    let errs = reg(vec![o.clone()]).validate();
    assert!(
        errs.contains(&ValidationError::ClosedWithoutEstablishedEvidence(
            "X".into()
        ))
    );
    assert!(errs.contains(&ValidationError::ClosedWithoutReviewer("X".into())));
    o.evidence.push(ev("e2", EvidenceClass::Established));
    o.reviewer_acceptance = Some("synthetic reviewer".into());
    assert_eq!(reg(vec![o]).validate(), vec![]);
}

#[test]
fn closed_obligation_with_open_dependency_rejected() {
    let mut o = ob("X", Proof, &["Y"]);
    o.status = ObligationStatus::Closed;
    o.evidence.push(ev("e", EvidenceClass::Established));
    o.reviewer_acceptance = Some("r".into());
    let errs = reg(vec![o, ob("Y", Proof, &[])]).validate();
    assert_eq!(
        errs,
        vec![ValidationError::ClosedWithOpenDependency {
            id: "X".into(),
            dep: "Y".into()
        }]
    );
}

#[test]
fn incomplete_records_rejected() {
    let mut o = ob("X", Proof, &[]);
    o.text = "  ".into();
    o.evidence.push(Evidence {
        id: "e".into(),
        class: EvidenceClass::Conditional,
        statement: "s".into(),
        source: SourceRef {
            locator: "".into(),
            sha256: "XYZ".into(),
        },
    });
    let errs = reg(vec![o]).validate();
    assert!(errs.contains(&ValidationError::EmptyField {
        record: "X".into(),
        field: "text"
    }));
    assert!(errs.contains(&ValidationError::EmptyField {
        record: "e".into(),
        field: "source.locator"
    }));
    assert!(errs.contains(&ValidationError::BadDigest {
        record: "e".into(),
        digest: "XYZ".into()
    }));
    assert!(!is_sha256_hex(&"AB".repeat(32)));
    assert!(is_sha256_hex(&"0f".repeat(32)));
}

#[test]
fn clause_classes_are_kept_separate() {
    let mut r = reg(vec![]);
    r.clauses = vec![
        clause("E1", ClauseClass::Established, vec![], None),
        clause("P1", ClauseClass::Proposed, vec![], Some("owner")),
        clause("P2", ClauseClass::Proposed, vec![], None),
        clause("P2", ClauseClass::Assumption, vec![src()], None),
    ];
    assert_eq!(
        r.validate(),
        vec![
            ValidationError::DuplicateClause("P2".into()),
            ValidationError::EstablishedClauseWithoutSource("E1".into()),
            ValidationError::ProposedClauseCarriesApproval("P1".into()),
        ]
    );
}

#[test]
fn evidence_partition_separates_classes() {
    let mut a = ob("A", Proof, &[]);
    a.evidence = vec![
        ev("x", EvidenceClass::Established),
        ev("y", EvidenceClass::Conditional),
    ];
    let mut b = ob("B", Proof, &[]);
    b.evidence = vec![
        ev("z", EvidenceClass::Unresolved),
        ev("w", EvidenceClass::Conditional),
    ];
    let r = reg(vec![a, b]);
    let m = r.evidence_by_class();
    let ids = |c: EvidenceClass| m[&c].iter().map(|v| v.id.as_str()).collect::<Vec<_>>();
    assert_eq!(ids(EvidenceClass::Established), vec!["x"]);
    assert_eq!(ids(EvidenceClass::Conditional), vec!["y", "w"]);
    assert_eq!(ids(EvidenceClass::Unresolved), vec!["z"]);
}

#[test]
fn validation_is_deterministic_and_order_independent() {
    let v = vec![
        ob("A", Proof, &["B"]),
        ob("B", Proof, &["A"]),
        ob("C", Proof, &["Z"]),
        ob("D", Proof, &["D"]),
    ];
    let mut w = v.clone();
    w.reverse();
    let (x, y) = (reg(v).validate(), reg(w).validate());
    assert_eq!(x, y);
    assert_eq!(x.len(), 3);
}

#[test]
fn canonical_register_is_valid_open_and_acyclic() {
    let r = canonical_register();
    assert_eq!(r.obligations.len(), 11);
    assert_eq!(r.validate(), vec![]);
    assert_eq!(r.find_cycle(), None);
    assert_eq!(r.open_count(), 11);
    let get = |id: &str| r.obligations.iter().find(|o| o.id == id).expect(id);
    assert!(get("AUD2-C1")
        .text
        .contains("equal 512-bit H_20 rank on distinct frames"));
    assert!(get("AUD2-JOINT")
        .text
        .contains("c1->c2 membership transfer"));
    let full = get("AUD2-FULL");
    assert!(!full.depends_on.contains(&"AUD2-FULL".to_string()));
    assert!(full.depends_on.contains(&"E_OTHER/PO-IMPL".to_string()));
    assert!(r
        .clauses
        .iter()
        .filter(|c| c.class == ClauseClass::Proposed)
        .all(|c| c.approved_by.is_none()));
    assert_eq!(r.evidence_by_class()[&EvidenceClass::Unresolved].len(), 1);
}
