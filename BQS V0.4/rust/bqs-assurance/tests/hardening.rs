//! ASSURANCE-002-R1 targeted tests (E01-E05). Deterministic synthetic
//! fixtures; the table provider is a lookup fixture, not a hash function.
use bqs_assurance::consistency::{
    canonical_consistency, compare_to_baseline, ConsistencyIssue as CI,
};
use bqs_assurance::graph::{dependency_diagnostics, CycleKind, DependencyIssue as DI};
use bqs_assurance::integrity::*;
use bqs_assurance::report::*;
use bqs_assurance::review::*;
use bqs_assurance::ObligationKind::{Decision, Proof, Specification};
use bqs_assurance::{
    canonical_register, Evidence, EvidenceClass, Obligation, ObligationKind, ObligationStatus,
    Register, SourceRef, ValidationError as VE,
};

fn hex(c: char) -> String {
    std::iter::repeat(c).take(64).collect()
}
fn src(l: &str, d: &str) -> SourceRef {
    SourceRef {
        locator: l.into(),
        sha256: d.into(),
    }
}
fn v(xs: &[&str]) -> Vec<String> {
    xs.iter().map(|s| s.to_string()).collect()
}
fn bytes(s: &'static str) -> Option<&'static [u8]> {
    Some(s.as_bytes())
}
fn ob(id: &str, kind: ObligationKind, deps: &[&str]) -> Obligation {
    Obligation {
        id: id.into(),
        kind,
        status: ObligationStatus::Open,
        text: format!("synthetic {id}"),
        depends_on: v(deps),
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
fn one(d: &str) -> Register {
    let mut o = ob("X", Proof, &[]);
    o.evidence.push(Evidence {
        id: "e1".into(),
        class: EvidenceClass::Conditional,
        statement: "s".into(),
        source: src("doc.md", d),
    });
    reg(vec![o])
}
struct Table(ProviderKind);
impl DigestProvider for Table {
    fn name(&self) -> &str {
        "table"
    }
    fn kind(&self) -> ProviderKind {
        self.0
    }
    fn sha256_hex(&self, c: &[u8]) -> Result<String, ProviderError> {
        if c == b"alpha" {
            Ok(hex('a'))
        } else if c == b"upper" {
            Ok(hex('A'))
        } else if c == b"bad" {
            Ok("not-a-digest".into())
        } else {
            Err(ProviderError::Unavailable("no fixture entry".into()))
        }
    }
}
struct Down;
impl DigestProvider for Down {
    fn name(&self) -> &str {
        "down"
    }
    fn kind(&self) -> ProviderKind {
        ProviderKind::ExternalApproved
    }
    fn sha256_hex(&self, _: &[u8]) -> Result<String, ProviderError> {
        Err(ProviderError::Unavailable("offline".into()))
    }
}
const APPROVED: Table = Table(ProviderKind::ExternalApproved);
const FIXTURE: Table = Table(ProviderKind::SyntheticFixture);
fn p(x: &dyn DigestProvider) -> Option<&dyn DigestProvider> {
    Some(x)
}

#[test]
fn valid_digest_syntax_is_well_formed_but_unverified() {
    let r = one(&hex('a'));
    assert_eq!(r.validate(), vec![]);
    assert_eq!(
        digest_syntax(&r.obligations[0].evidence[0].source),
        DigestSyntax::Valid
    );
    assert_eq!(
        integrity_report(&r, None, None),
        vec![("e1".to_string(), IntegrityStatus::Unverified)]
    );
}

#[test]
fn digest_syntax_alone_never_establishes_integrity() {
    let st = verify_document(&src("doc.md", &hex('a')), bytes("alpha"), None);
    assert_eq!(
        st,
        IntegrityStatus::VerificationUnavailable("no approved digest provider supplied".into())
    );
    assert!(!st.is_content_verified());
}

#[test]
fn invalid_digest_syntax_rejected_before_content() {
    for d in [String::new(), "abc".into(), hex('A'), hex('g')] {
        assert_eq!(digest_syntax(&src("doc.md", &d)), DigestSyntax::Invalid);
        assert_eq!(
            verify_document(&src("doc.md", &d), bytes("alpha"), p(&APPROVED)),
            IntegrityStatus::InvalidDigestSyntax
        );
    }
}

#[test]
fn missing_document_reported() {
    assert_eq!(
        verify_document(&src("doc.md", &hex('a')), None, p(&APPROVED)),
        IntegrityStatus::DocumentMissing
    );
    let store = DocumentStore::default();
    assert_eq!(
        integrity_report(&one(&hex('a')), Some(&store), p(&APPROVED)),
        vec![("e1".to_string(), IntegrityStatus::DocumentMissing)]
    );
}

#[test]
fn digest_mismatch_reports_expected_and_actual() {
    assert_eq!(
        verify_document(&src("doc.md", &hex('b')), bytes("alpha"), p(&APPROVED)),
        IntegrityStatus::DigestMismatch {
            expected: hex('b'),
            actual: hex('a')
        }
    );
}

#[test]
fn approved_and_synthetic_matches_are_distinct() {
    let s = src("doc.md", &hex('a'));
    let a = verify_document(&s, bytes("alpha"), p(&APPROVED));
    assert_eq!(
        a,
        IntegrityStatus::Verified {
            provider: "table".into()
        }
    );
    assert!(a.is_content_verified());
    let f = verify_document(&s, bytes("alpha"), p(&FIXTURE));
    assert_eq!(
        f,
        IntegrityStatus::MatchedBySyntheticFixture {
            provider: "table".into()
        }
    );
    assert!(!f.is_content_verified());
    assert!(verify_document(&s, bytes("upper"), p(&APPROVED)).is_content_verified());
}

#[test]
fn unavailable_or_malformed_provider_keeps_unverified_state() {
    let s = src("doc.md", &hex('a'));
    assert_eq!(
        verify_document(&s, bytes("alpha"), p(&Down)),
        IntegrityStatus::VerificationUnavailable("offline".into())
    );
    assert!(matches!(
        verify_document(&s, bytes("bad"), p(&APPROVED)),
        IntegrityStatus::VerificationUnavailable(_)
    ));
    assert!(matches!(
        verify_document(&s, bytes("other"), p(&APPROVED)),
        IntegrityStatus::VerificationUnavailable(_)
    ));
}

#[test]
fn valid_acyclic_graph_has_clean_diagnostics() {
    let r = reg(vec![
        ob("S1", Specification, &[]),
        ob("S2", Specification, &["S1"]),
        ob("D", Decision, &["S2"]),
        ob("P", Proof, &["D", "S1"]),
    ]);
    assert_eq!(r.validate(), vec![]);
    assert!(dependency_diagnostics(&r).is_clean());
}

#[test]
fn duplicate_unknown_and_self_dependencies_diagnosed() {
    let d = dependency_diagnostics(&reg(vec![ob("A", Proof, &["Z", "A"]), ob("A", Proof, &[])]));
    assert_eq!(
        d.issues,
        vec![
            DI::DuplicateIdentifier("A".into()),
            DI::UnknownDependency {
                from: "A".into(),
                to: "Z".into()
            },
            DI::SelfDependency("A".into())
        ]
    );
}

#[test]
fn direct_cycle_classified_with_path() {
    let d = dependency_diagnostics(&reg(vec![ob("B", Proof, &["A"]), ob("A", Proof, &["B"])]));
    assert_eq!(
        d.issues,
        vec![DI::Cycle {
            kind: CycleKind::Direct,
            path: v(&["A", "B", "A"])
        }]
    );
}

#[test]
fn indirect_cycle_classified_with_path() {
    let r = reg(vec![
        ob("C", Proof, &["A"]),
        ob("A", Proof, &["B"]),
        ob("B", Proof, &["C"]),
    ]);
    assert_eq!(
        dependency_diagnostics(&r).issues,
        vec![DI::Cycle {
            kind: CycleKind::Indirect,
            path: v(&["A", "B", "C", "A"])
        }]
    );
    assert!(r.validate().contains(&VE::Cycle(v(&["A", "B", "C", "A"]))));
}

#[test]
fn transitive_specification_to_proof_reported_with_path() {
    let r = reg(vec![
        ob("S", Specification, &["D"]),
        ob("D", Decision, &["P"]),
        ob("P", Proof, &[]),
    ]);
    assert_eq!(
        r.validate(),
        vec![VE::SpecificationTransitivelyDependsOnProof {
            spec: "S".into(),
            path: v(&["S", "D", "P"])
        }]
    );
    assert_eq!(
        dependency_diagnostics(&r).issues,
        vec![DI::SpecificationToProof {
            spec: "S".into(),
            path: v(&["S", "D", "P"])
        }]
    );
}

#[test]
fn direct_and_chained_specification_to_proof_paths() {
    let direct = reg(vec![ob("S", Specification, &["P"]), ob("P", Proof, &[])]);
    assert_eq!(
        direct.validate(),
        vec![VE::SpecificationDependsOnProof {
            spec: "S".into(),
            proof: "P".into()
        }]
    );
    let chained = reg(vec![
        ob("S1", Specification, &["S2"]),
        ob("S2", Specification, &["P"]),
        ob("P", Proof, &[]),
    ]);
    assert_eq!(
        chained.validate(),
        vec![
            VE::SpecificationDependsOnProof {
                spec: "S2".into(),
                proof: "P".into()
            },
            VE::SpecificationTransitivelyDependsOnProof {
                spec: "S1".into(),
                path: v(&["S1", "S2", "P"])
            },
        ]
    );
}

#[test]
fn dependency_diagnostics_are_deterministic() {
    let xs = vec![
        ob("E", Proof, &["C"]),
        ob("A", Proof, &["B"]),
        ob("B", Proof, &["A"]),
        ob("C", Proof, &["D"]),
        ob("D", Proof, &["E"]),
        ob("S", Specification, &["A"]),
    ];
    let mut ys = xs.clone();
    ys.reverse();
    let a = dependency_diagnostics(&reg(xs));
    assert_eq!(a, dependency_diagnostics(&reg(ys)));
    assert_eq!(
        a.issues,
        vec![
            DI::Cycle {
                kind: CycleKind::Direct,
                path: v(&["A", "B", "A"])
            },
            DI::Cycle {
                kind: CycleKind::Indirect,
                path: v(&["C", "D", "E", "C"])
            },
            DI::SpecificationToProof {
                spec: "S".into(),
                path: v(&["S", "A"])
            },
        ]
    );
}

#[test]
fn reviewer_name_is_only_a_declaration() {
    let mut o = ob("X", Proof, &[]);
    o.status = ObligationStatus::Closed;
    o.evidence.push(Evidence {
        id: "e".into(),
        class: EvidenceClass::Established,
        statement: "s".into(),
        source: src("doc.md", &hex('a')),
    });
    o.reviewer_acceptance = Some("Astra".into());
    let r = reg(vec![o.clone()]);
    assert_eq!(r.validate(), vec![]);
    let rec = ReviewRecord::from_declaration(&o);
    assert_eq!(rec.identity, IdentityStatus::DeclaredUnauthenticated);
    assert_eq!(review_provenance(&rec), ReviewProvenance::DeclarationOnly);
    let a = assess(&r, None, None, &[]);
    assert_eq!(
        a.provenance,
        vec![("X".to_string(), ReviewProvenance::DeclarationOnly)]
    );
    assert_eq!(
        a.scientific,
        ScientificQualification::NotAssessedByThisCrate
    );
}

type Mutation = fn(&mut ReviewRecord);

#[test]
fn review_provenance_states_are_distinct() {
    let full = ReviewRecord {
        obligation_id: "X".into(),
        reviewer_declared: Some("Astra".into()),
        identity: IdentityStatus::DeclaredUnauthenticated,
        review_document: Some(src("review.md", &hex('c'))),
        document_integrity: IntegrityStatus::Verified {
            provider: "table".into(),
        },
        independence: Independence::ConfirmedByOwnerRecord,
    };
    assert_eq!(
        review_provenance(&full),
        ReviewProvenance::RecordedIdentityUnauthenticated
    );
    let cases: Vec<(Mutation, ReviewProvenance)> = vec![
        (
            |x| x.reviewer_declared = Some(" ".into()),
            ReviewProvenance::NoReviewerDeclared,
        ),
        (
            |x| x.review_document = None,
            ReviewProvenance::DeclarationOnly,
        ),
        (
            |x| x.document_integrity = IntegrityStatus::Unverified,
            ReviewProvenance::DocumentIntegrityUnverified(IntegrityStatus::Unverified),
        ),
        (
            |x| {
                x.document_integrity = IntegrityStatus::MatchedBySyntheticFixture {
                    provider: "t".into(),
                }
            },
            ReviewProvenance::DocumentIntegrityUnverified(
                IntegrityStatus::MatchedBySyntheticFixture {
                    provider: "t".into(),
                },
            ),
        ),
        (
            |x| {
                x.document_integrity = IntegrityStatus::DigestMismatch {
                    expected: "a".into(),
                    actual: "b".into(),
                }
            },
            ReviewProvenance::DocumentDigestMismatch,
        ),
        (
            |x| x.independence = Independence::DeclaredUnconfirmed,
            ReviewProvenance::IndependenceUnconfirmed,
        ),
    ];
    for (mutate, want) in cases {
        let mut x = full.clone();
        mutate(&mut x);
        assert_eq!(review_provenance(&x), want);
    }
}

#[test]
fn canonical_register_preserves_eleven_open_obligations() {
    let r = canonical_register();
    assert_eq!(canonical_consistency(&r), vec![]);
    let mut ids: Vec<&str> = r.obligations.iter().map(|o| o.id.as_str()).collect();
    ids.sort();
    assert_eq!(
        ids,
        vec![
            "AUD2-C1",
            "AUD2-CN",
            "AUD2-FULL",
            "AUD2-HIST",
            "AUD2-JOINT",
            "AUD2-REC",
            "AUD2-RES",
            "AUD2-WIN",
            "C2-INST",
            "E_OTHER/PO-IMPL",
            "LC-A2-MAP"
        ]
    );
    assert!(r
        .obligations
        .iter()
        .all(|o| o.status == ObligationStatus::Open));
}

#[test]
fn baseline_inconsistencies_are_detected() {
    let base = canonical_register();
    let mut r = base.clone();
    r.obligations.retain(|o| o.id != "AUD2-CN");
    let c1 = r
        .obligations
        .iter()
        .find(|o| o.id == "AUD2-C1")
        .unwrap()
        .clone();
    r.obligations.push(c1);
    r.obligations.push(ob("AUD2-NEW", Proof, &[]));
    for o in r.obligations.iter_mut() {
        match o.id.as_str() {
            "AUD2-JOINT" => o.text.push_str(" (edited)"),
            "AUD2-HIST" => o.status = ObligationStatus::Closed,
            "AUD2-RES" => o.kind = Specification,
            "AUD2-WIN" => o.depends_on.clear(),
            _ => {}
        }
    }
    let weak = r
        .obligations
        .iter_mut()
        .find(|o| {
            o.evidence
                .iter()
                .any(|e| e.class != EvidenceClass::Established)
        })
        .unwrap();
    let wid = weak.id.clone();
    let e = weak
        .evidence
        .iter_mut()
        .find(|e| e.class != EvidenceClass::Established)
        .unwrap();
    let (eid, from) = (e.id.clone(), e.class);
    e.class = EvidenceClass::Established;
    let found = compare_to_baseline(&base, &r);
    let s = |x: &str| x.to_string();
    for want in [
        CI::Missing(s("AUD2-CN")),
        CI::Duplicate(s("AUD2-C1")),
        CI::Unexpected(s("AUD2-NEW")),
        CI::TextChanged(s("AUD2-JOINT")),
        CI::StatusPromoted(s("AUD2-HIST")),
        CI::KindChanged(s("AUD2-RES")),
        CI::DependenciesChanged(s("AUD2-WIN")),
        CI::EvidenceStrengthened {
            obligation: wid,
            evidence: eid,
            from,
            to: EvidenceClass::Established,
        },
    ] {
        assert!(found.contains(&want), "{want:?}");
    }
}

#[test]
fn diagnostics_layers_are_separate_and_never_qualify() {
    let r = canonical_register();
    let n: usize = r.obligations.iter().map(|o| o.evidence.len()).sum();
    let a = assess(&r, None, None, &[]);
    assert_eq!(a.structural, StructuralOutcome::WellFormed);
    assert!(a.dependencies.is_clean());
    assert_eq!(a.integrity, IntegrityOutcome::NotAttempted { evidence: n });
    assert_eq!(
        a.scientific,
        ScientificQualification::NotAssessedByThisCrate
    );
    let empty = DocumentStore::default();
    match assess(&r, Some(&empty), None, &[]).integrity {
        IntegrityOutcome::Incomplete {
            verified: 0,
            unresolved,
        } => assert!(
            unresolved.len() == n
                && unresolved
                    .iter()
                    .all(|(_, s)| *s == IntegrityStatus::DocumentMissing)
        ),
        other => panic!("{other:?}"),
    }
    let mut store = DocumentStore::default();
    store.insert("doc.md", b"alpha");
    assert_eq!(
        assess(&one(&hex('a')), Some(&store), p(&APPROVED), &[]).integrity,
        IntegrityOutcome::AllVerified { evidence: 1 }
    );
    assert!(matches!(
        assess(&one(&hex('a')), Some(&store), p(&FIXTURE), &[]).integrity,
        IntegrityOutcome::Incomplete { verified: 0, .. }
    ));
    assert_eq!(
        assess(&reg(vec![]), None, None, &[]).integrity,
        IntegrityOutcome::NoEvidenceRecords
    );
}
