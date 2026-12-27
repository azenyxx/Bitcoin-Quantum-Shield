//! Evidence inventory validation (ASSURANCE-004, E02). This checks document
//! metadata only. It reuses `integrity` for digest syntax and `graph` for
//! dependency analysis. A clean inventory says nothing about scientific validity.

use crate::graph::{dependency_diagnostics, DependencyIssue};
use crate::integrity::{digest_syntax, DigestSyntax};
use crate::{Obligation, ObligationKind, ObligationStatus, Register, SourceRef};
use std::collections::btree_map::Entry;
use std::collections::BTreeMap;

pub const HEADER: &str = "BQS-INVENTORY-NORMALIZED/1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifact {
    pub id: String,
    pub source_archive: String,
    pub path: String,
    pub sha256: String,
    pub version: String,
    pub supersedes: Option<String>,
    pub depends_on: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum InventoryIssue {
    DuplicateArtifact(String),
    MissingSourceReference(String),
    InvalidDigest(String),
    UnknownSupersededArtifact { id: String, target: String },
    InconsistentVersion { id: String, detail: String },
    UnresolvedDependency { from: String, to: String },
    DependencyCycle(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InventoryFormatError {
    MissingHeader,
    BadHeader(String),
    BadLine { line: usize, reason: String },
    CountMismatch { declared: usize, found: usize },
}

/// Sorted, de-duplicated inventory diagnostics.
pub fn validate_inventory(items: &[Artifact]) -> Vec<InventoryIssue> {
    use InventoryIssue::*;
    let mut out = Vec::new();
    let mut by_id: BTreeMap<&str, &Artifact> = BTreeMap::new();
    let mut place: BTreeMap<(&str, &str), &str> = BTreeMap::new();
    for a in items {
        match by_id.entry(a.id.as_str()) {
            Entry::Occupied(_) => out.push(DuplicateArtifact(a.id.clone())),
            Entry::Vacant(v) => {
                v.insert(a);
            }
        }
        if a.source_archive.trim().is_empty() || a.path.trim().is_empty() {
            out.push(MissingSourceReference(a.id.clone()));
        }
        let src = SourceRef {
            locator: a.path.clone(),
            sha256: a.sha256.clone(),
        };
        if digest_syntax(&src) == DigestSyntax::Invalid {
            out.push(InvalidDigest(a.id.clone()));
        }
        if a.version.trim().is_empty() {
            out.push(InconsistentVersion {
                id: a.id.clone(),
                detail: "missing version".into(),
            });
        }
        if let Some(v) = place.insert(
            (a.source_archive.as_str(), a.path.as_str()),
            a.version.as_str(),
        ) {
            if v != a.version {
                out.push(InconsistentVersion {
                    id: a.id.clone(),
                    detail: format!("same archive and path recorded as {v} and {}", a.version),
                });
            }
        }
    }
    for a in items {
        if let Some(t) = &a.supersedes {
            match by_id.get(t.as_str()) {
                None => out.push(UnknownSupersededArtifact {
                    id: a.id.clone(),
                    target: t.clone(),
                }),
                Some(old) if old.version == a.version && old.sha256 != a.sha256 => {
                    out.push(InconsistentVersion {
                        id: a.id.clone(),
                        detail: format!("supersedes {t} with changed content but the same version"),
                    })
                }
                Some(_) => {}
            }
        }
    }
    let reg = Register {
        obligations: items
            .iter()
            .map(|a| Obligation {
                id: a.id.clone(),
                kind: ObligationKind::Decision,
                status: ObligationStatus::Open,
                text: a.path.clone(),
                depends_on: a.depends_on.clone(),
                evidence: Vec::new(),
                reviewer_acceptance: None,
            })
            .collect(),
        clauses: Vec::new(),
    };
    for issue in dependency_diagnostics(&reg).issues {
        match issue {
            DependencyIssue::UnknownDependency { from, to } => {
                out.push(UnresolvedDependency { from, to })
            }
            DependencyIssue::SelfDependency(id) => out.push(DependencyCycle(vec![id.clone(), id])),
            DependencyIssue::Cycle { path, .. } => out.push(DependencyCycle(path)),
            _ => {}
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Parses `BQS-INVENTORY-NORMALIZED/1`, written by `tools/verify_release.py export-inventory`.
pub fn parse_inventory_normalized(text: &str) -> Result<Vec<Artifact>, InventoryFormatError> {
    let mut lines = text.lines().enumerate();
    let (_, head) = lines.next().ok_or(InventoryFormatError::MissingHeader)?;
    let declared = head
        .strip_prefix(HEADER)
        .and_then(|r| r.strip_prefix(" count="))
        .and_then(|n| n.parse::<usize>().ok())
        .ok_or_else(|| InventoryFormatError::BadHeader(head.to_string()))?;
    let mut out = Vec::new();
    for (i, l) in lines {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() != 8 || f[0] != "ARTIFACT" || f[1].is_empty() {
            return Err(InventoryFormatError::BadLine {
                line: i + 1,
                reason: "expected ARTIFACT and 7 tab-separated fields".into(),
            });
        }
        out.push(Artifact {
            id: f[1].to_string(),
            source_archive: f[2].to_string(),
            path: f[3].to_string(),
            sha256: f[4].to_string(),
            version: f[5].to_string(),
            supersedes: if f[6] == "-" {
                None
            } else {
                Some(f[6].to_string())
            },
            depends_on: if f[7].is_empty() {
                Vec::new()
            } else {
                f[7].split(',').map(String::from).collect()
            },
        });
    }
    if out.len() != declared {
        return Err(InventoryFormatError::CountMismatch {
            declared,
            found: out.len(),
        });
    }
    Ok(out)
}
