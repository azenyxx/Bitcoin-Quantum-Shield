//! Review provenance (E03). A reviewer name is a declaration. Document
//! integrity of a review artifact says nothing about who wrote it: this
//! crate cannot authenticate identities, so identity is always
//! `DeclaredUnauthenticated`. Nothing here approves a conclusion or closes
//! an obligation.

use crate::integrity::IntegrityStatus;
use crate::{Obligation, SourceRef};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IdentityStatus {
    DeclaredUnauthenticated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Independence {
    NotDeclared,
    DeclaredUnconfirmed,
    ConfirmedByOwnerRecord,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewRecord {
    pub obligation_id: String,
    pub reviewer_declared: Option<String>,
    pub identity: IdentityStatus,
    pub review_document: Option<SourceRef>,
    pub document_integrity: IntegrityStatus,
    pub independence: Independence,
}

impl ReviewRecord {
    /// Record built from `Obligation::reviewer_acceptance` alone.
    pub fn from_declaration(o: &Obligation) -> Self {
        let declared = o
            .reviewer_acceptance
            .clone()
            .filter(|s| !s.trim().is_empty());
        let independence = if declared.is_some() {
            Independence::DeclaredUnconfirmed
        } else {
            Independence::NotDeclared
        };
        ReviewRecord {
            obligation_id: o.id.clone(),
            reviewer_declared: declared,
            identity: IdentityStatus::DeclaredUnauthenticated,
            review_document: None,
            document_integrity: IntegrityStatus::Unverified,
            independence,
        }
    }
}

/// Every variant short of the last is unverified provenance; the last is
/// still not an approval and still has an unauthenticated identity.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReviewProvenance {
    NoReviewerDeclared,
    DeclarationOnly,
    DocumentIntegrityUnverified(IntegrityStatus),
    DocumentDigestMismatch,
    IndependenceUnconfirmed,
    RecordedIdentityUnauthenticated,
}

pub fn review_provenance(r: &ReviewRecord) -> ReviewProvenance {
    use ReviewProvenance::*;
    match r.reviewer_declared.as_deref() {
        Some(s) if !s.trim().is_empty() => {}
        _ => return NoReviewerDeclared,
    }
    if r.review_document.is_none() {
        return DeclarationOnly;
    }
    match &r.document_integrity {
        IntegrityStatus::Verified { .. } => {}
        IntegrityStatus::DigestMismatch { .. } => return DocumentDigestMismatch,
        other => return DocumentIntegrityUnverified(other.clone()),
    }
    if r.independence != Independence::ConfirmedByOwnerRecord {
        return IndependenceUnconfirmed;
    }
    RecordedIdentityUnauthenticated
}
