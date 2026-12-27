//! ASSURANCE-003 integration tests. Synthetic text documents only.
use bqs_assurance::graph::dependency_diagnostics;
use bqs_assurance::integrity::*;
use bqs_assurance::register::*;
use bqs_assurance::review::*;
use bqs_assurance::{canonical_register, ObligationKind, ObligationStatus, SourceRef};

const NORMALIZED: &str = include_str!("data/canonical-register.normalized");
const REFORMATTED: &str = include_str!("data/canonical-register.reformatted.normalized");
const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

fn doc(digest: &str) -> SourceRef {
    SourceRef {
        locator: "note.txt".into(),
        sha256: digest.into(),
    }
}
fn dp(x: &dyn DigestProvider) -> Option<&dyn DigestProvider> {
    Some(x)
}
fn abc() -> Option<&'static [u8]> {
    Some(&b"abc"[..])
}

struct Fixture;
impl DigestProvider for Fixture {
    fn name(&self) -> &str {
        "fixture"
    }
    fn kind(&self) -> ProviderKind {
        ProviderKind::SyntheticFixture
    }
    fn sha256_hex(&self, _: &[u8]) -> Result<String, ProviderError> {
        Ok(ABC.into())
    }
}
struct Fails;
impl DigestProvider for Fails {
    fn name(&self) -> &str {
        "fails"
    }
    fn kind(&self) -> ProviderKind {
        ProviderKind::ExternalApproved
    }
    fn sha256_hex(&self, _: &[u8]) -> Result<String, ProviderError> {
        Err(ProviderError::Unavailable("down".into()))
    }
}
struct Garbage;
impl DigestProvider for Garbage {
    fn name(&self) -> &str {
        "garbage"
    }
    fn kind(&self) -> ProviderKind {
        ProviderKind::ExternalApproved
    }
    fn sha256_hex(&self, _: &[u8]) -> Result<String, ProviderError> {
        Ok("zz".into())
    }
}

#[test]
fn adapter_output_matches_rust_records_and_keeps_eleven_open() {
    let entries = parse_normalized(NORMALIZED).expect("well-formed adapter output");
    assert_eq!(entries.len(), 11);
    assert!(entries.iter().all(|e| e.open));
    assert_eq!(compare(&entries, &canonical_register()), vec![]);
}

#[test]
fn harmless_json_reformatting_does_not_change_comparison() {
    assert_ne!(NORMALIZED, REFORMATTED);
    assert_eq!(parse_normalized(NORMALIZED), parse_normalized(REFORMATTED));
}

#[test]
fn malformed_normalized_input_is_rejected_explicitly() {
    use NormalizedError::*;
    let h = "BQS-REGISTER-NORMALIZED/1 count=1\n";
    assert_eq!(parse_normalized(""), Err(MissingHeader));
    assert!(matches!(
        parse_normalized("{\"obligations\": []}\n"),
        Err(BadHeader(_))
    ));
    for body in [
        "OBLIGATION\tX\tproof\n",
        "OBLIGATION\tX\tbogus\tOPEN\t\n",
        "OBLIGATION\tX\tproof\tMAYBE\t\n",
        "RECORD\tX\tproof\tOPEN\t\n",
    ] {
        assert!(
            matches!(
                parse_normalized(&format!("{h}{body}")),
                Err(BadLine { line: 2, .. })
            ),
            "{body:?}"
        );
    }
    assert_eq!(
        parse_normalized(h),
        Err(CountMismatch {
            declared: 1,
            found: 0
        })
    );
    assert_eq!(
        parse_normalized(&format!("{h}OBLIGATION\tX\tproof\tOPEN\t\n")).map(|v| v.len()),
        Ok(1)
    );
}

#[test]
fn register_comparison_detects_inconsistencies() {
    let mut entries = parse_normalized(NORMALIZED).unwrap();
    entries.retain(|e| e.id != "AUD2-CN");
    let dup = entries[0].clone();
    entries.push(dup.clone());
    for e in entries.iter_mut() {
        match e.id.as_str() {
            "AUD2-HIST" => e.open = false,
            "AUD2-WIN" => e.depends_on.clear(),
            "AUD2-RES" => e.kind = ObligationKind::Specification,
            _ => {}
        }
    }
    entries.push(RegisterEntry {
        id: "AUD2-NEW".into(),
        kind: ObligationKind::Proof,
        open: true,
        depends_on: vec![],
    });
    let mut r = canonical_register();
    let c1 = r
        .obligations
        .iter()
        .find(|o| o.id == "AUD2-C1")
        .unwrap()
        .clone();
    r.obligations.push(c1);
    let found = compare(&entries, &r);
    let s = |x: &str| x.to_string();
    for want in [
        RegisterIssue::Missing(s("AUD2-NEW")),
        RegisterIssue::Duplicate(s("AUD2-C1")),
        RegisterIssue::DuplicateInReference(dup.id.clone()),
        RegisterIssue::Unexpected(s("AUD2-CN")),
        RegisterIssue::KindInconsistent(s("AUD2-RES")),
        RegisterIssue::StatusInconsistent(s("AUD2-HIST")),
        RegisterIssue::DependencyInconsistent(s("AUD2-WIN")),
    ] {
        assert!(found.contains(&want), "{want:?}");
    }
}

#[test]
fn canonical_dependency_diagnostics_are_clean_and_deterministic() {
    let r = canonical_register();
    let mut rev = r.clone();
    rev.obligations.reverse();
    let a = dependency_diagnostics(&r);
    assert!(a.is_clean());
    assert_eq!(a, dependency_diagnostics(&rev));
}

#[test]
fn missing_provider_failure_and_malformed_result_are_distinct() {
    assert!(matches!(
        verify_document(&doc(ABC), abc(), None),
        IntegrityStatus::VerificationUnavailable(_)
    ));
    assert_eq!(
        provider_outcome(&Fails, b"abc"),
        ProviderOutcome::Failed("down".into())
    );
    assert_eq!(
        provider_outcome(&Garbage, b"abc"),
        ProviderOutcome::Malformed("zz".into())
    );
    assert!(!verify_document(&doc(ABC), abc(), dp(&Fails)).is_content_verified());
    assert!(!verify_document(&doc(ABC), abc(), dp(&Garbage)).is_content_verified());
}

#[test]
fn synthetic_fixture_is_never_independent_verification() {
    let st = verify_document(&doc(ABC), abc(), dp(&Fixture));
    assert_eq!(
        st,
        IntegrityStatus::MatchedBySyntheticFixture {
            provider: "fixture".into()
        }
    );
    assert!(!st.is_content_verified());
}

#[test]
fn system_utility_verifies_ordinary_text_or_reports_unavailable() {
    let p = SystemSha256sum;
    match provider_outcome(&p, b"abc") {
        ProviderOutcome::Digest(d) => {
            assert_eq!(d, ABC);
            assert_eq!(
                verify_document(&doc(ABC), abc(), dp(&p)),
                IntegrityStatus::Verified {
                    provider: "system sha256sum".into()
                }
            );
            let wrong = "0".repeat(64);
            assert!(matches!(
                verify_document(&doc(&wrong), abc(), dp(&p)),
                IntegrityStatus::DigestMismatch { .. }
            ));
        }
        ProviderOutcome::Failed(_) => {
            assert!(matches!(
                verify_document(&doc(ABC), abc(), dp(&p)),
                IntegrityStatus::VerificationUnavailable(_)
            ));
        }
        ProviderOutcome::Malformed(m) => panic!("malformed utility output: {m}"),
    }
}

#[test]
fn verified_review_document_does_not_authenticate_reviewer() {
    let r = ReviewRecord {
        obligation_id: "AUD2-HIST".into(),
        reviewer_declared: Some("Astra".into()),
        identity: IdentityStatus::DeclaredUnauthenticated,
        review_document: Some(doc(ABC)),
        document_integrity: IntegrityStatus::Verified {
            provider: "system sha256sum".into(),
        },
        independence: Independence::ConfirmedByOwnerRecord,
    };
    assert_eq!(
        review_provenance(&r),
        ReviewProvenance::RecordedIdentityUnauthenticated
    );
    assert_eq!(r.identity, IdentityStatus::DeclaredUnauthenticated);
    assert!(canonical_register()
        .obligations
        .iter()
        .all(|o| o.status == ObligationStatus::Open));
}
