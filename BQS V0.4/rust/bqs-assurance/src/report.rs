//! Typed diagnostics (E05): structural validation, document integrity,
//! reviewer provenance and scientific qualification are separate fields.
//! Scientific qualification is never assessed by this crate.

use crate::graph::{dependency_diagnostics, DependencyDiagnostics};
use crate::integrity::{integrity_report, DigestProvider, DocumentStore, IntegrityStatus};
use crate::review::{review_provenance, ReviewProvenance, ReviewRecord};
use crate::{Register, ValidationError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructuralOutcome {
    WellFormed,
    Invalid(Vec<ValidationError>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntegrityOutcome {
    NoEvidenceRecords,
    NotAttempted {
        evidence: usize,
    },
    AllVerified {
        evidence: usize,
    },
    Incomplete {
        verified: usize,
        unresolved: Vec<(String, IntegrityStatus)>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScientificQualification {
    NotAssessedByThisCrate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssuranceReport {
    pub structural: StructuralOutcome,
    pub dependencies: DependencyDiagnostics,
    pub integrity: IntegrityOutcome,
    pub provenance: Vec<(String, ReviewProvenance)>,
    pub scientific: ScientificQualification,
}

pub fn assess(
    r: &Register,
    store: Option<&DocumentStore>,
    provider: Option<&dyn DigestProvider>,
    reviews: &[ReviewRecord],
) -> AssuranceReport {
    let errs = r.validate();
    let structural = if errs.is_empty() {
        StructuralOutcome::WellFormed
    } else {
        StructuralOutcome::Invalid(errs)
    };
    let checks = integrity_report(r, store, provider);
    let n = checks.len();
    let integrity = if n == 0 {
        IntegrityOutcome::NoEvidenceRecords
    } else if store.is_none() {
        IntegrityOutcome::NotAttempted { evidence: n }
    } else {
        let unresolved: Vec<_> = checks
            .into_iter()
            .filter(|(_, s)| !s.is_content_verified())
            .collect();
        if unresolved.is_empty() {
            IntegrityOutcome::AllVerified { evidence: n }
        } else {
            IntegrityOutcome::Incomplete {
                verified: n - unresolved.len(),
                unresolved,
            }
        }
    };
    let mut provenance: Vec<(String, ReviewProvenance)> = reviews
        .iter()
        .map(|x| (x.obligation_id.clone(), review_provenance(x)))
        .collect();
    for o in &r.obligations {
        if o.reviewer_acceptance.is_some() && !reviews.iter().any(|x| x.obligation_id == o.id) {
            provenance.push((
                o.id.clone(),
                review_provenance(&ReviewRecord::from_declaration(o)),
            ));
        }
    }
    provenance.sort();
    AssuranceReport {
        structural,
        dependencies: dependency_diagnostics(r),
        integrity,
        provenance,
        scientific: ScientificQualification::NotAssessedByThisCrate,
    }
}
