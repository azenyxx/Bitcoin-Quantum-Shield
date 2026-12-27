//! bqs-assurance: typed assurance records for BQS V0.4 (non-cryptographic).
//!
//! Validates documentary structure only: record completeness, unique
//! identifiers, dependency graphs and the separation of established,
//! conditional and unresolved evidence. It performs no cryptography, links to
//! no BQS kernel, and exposes no API that changes a status or an evidence
//! class, so nothing can be promoted automatically. Passing validation means
//! a record is well formed, not that anything is secure.

use std::collections::{BTreeMap, BTreeSet};

mod canonical;
pub use canonical::canonical_register;
pub mod consistency;
pub mod graph;
pub mod integrity;
pub mod inventory;
pub mod register;
pub mod report;
pub mod review;

/// Evidence strength. Ordering is used only for deterministic grouping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvidenceClass {
    /// Exact arithmetic or an accepted structural result.
    Established,
    /// Holds only under stated, unverified premises.
    Conditional,
    /// Missing, unknown or unbounded.
    Unresolved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObligationKind {
    Specification,
    Decision,
    Proof,
    ImplementationLayer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObligationStatus {
    Open,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClauseClass {
    Established,
    Proposed,
    Assumption,
    ProofDependency,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRef {
    pub locator: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub id: String,
    pub class: EvidenceClass,
    pub statement: String,
    pub source: SourceRef,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Obligation {
    pub id: String,
    pub kind: ObligationKind,
    pub status: ObligationStatus,
    pub text: String,
    pub depends_on: Vec<String>,
    pub evidence: Vec<Evidence>,
    /// Reviewer identity declaration only; required before `Closed` is structurally
    /// well formed. Never authenticated approval (see `review`).
    pub reviewer_acceptance: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecClause {
    pub id: String,
    pub component: String,
    pub class: ClauseClass,
    pub text: String,
    pub sources: Vec<SourceRef>,
    /// Owner approval. A `Proposed` clause must not carry one: approval is a
    /// separate, explicit re-registration, never an in-place flag.
    pub approved_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ValidationError {
    EmptyField {
        record: String,
        field: &'static str,
    },
    BadDigest {
        record: String,
        digest: String,
    },
    DuplicateObligation(String),
    DuplicateClause(String),
    UnknownDependency {
        from: String,
        to: String,
    },
    SelfDependency(String),
    Cycle(Vec<String>),
    SpecificationDependsOnProof {
        spec: String,
        proof: String,
    },
    ClosedWithoutEstablishedEvidence(String),
    ClosedWithoutReviewer(String),
    ClosedWithOpenDependency {
        id: String,
        dep: String,
    },
    EstablishedClauseWithoutSource(String),
    ProposedClauseCarriesApproval(String),
    /// A specification reaches a proof through two or more documentary edges.
    SpecificationTransitivelyDependsOnProof {
        spec: String,
        path: Vec<String>,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Register {
    pub obligations: Vec<Obligation>,
    pub clauses: Vec<SpecClause>,
}

/// True for exactly 64 lowercase hexadecimal characters.
pub fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn blank(s: &str) -> bool {
    s.trim().is_empty()
}

fn name(s: &str) -> String {
    if blank(s) {
        "<unnamed>".into()
    } else {
        s.to_string()
    }
}

fn check_source(record: &str, s: &SourceRef, e: &mut Vec<ValidationError>) {
    if blank(&s.locator) {
        e.push(ValidationError::EmptyField {
            record: name(record),
            field: "source.locator",
        });
    }
    if !is_sha256_hex(&s.sha256) {
        e.push(ValidationError::BadDigest {
            record: name(record),
            digest: s.sha256.clone(),
        });
    }
}

impl Register {
    /// All structural violations, sorted and de-duplicated (deterministic).
    pub fn validate(&self) -> Vec<ValidationError> {
        use ValidationError::*;
        let mut e = Vec::new();
        let mut by_id: BTreeMap<&str, &Obligation> = BTreeMap::new();
        for o in &self.obligations {
            if blank(&o.id) {
                e.push(EmptyField {
                    record: name(&o.id),
                    field: "id",
                });
            }
            if blank(&o.text) {
                e.push(EmptyField {
                    record: name(&o.id),
                    field: "text",
                });
            }
            if by_id.contains_key(o.id.as_str()) {
                e.push(DuplicateObligation(o.id.clone()));
            } else {
                by_id.insert(&o.id, o);
            }
            for v in &o.evidence {
                if blank(&v.id) {
                    e.push(EmptyField {
                        record: name(&o.id),
                        field: "evidence.id",
                    });
                }
                if blank(&v.statement) {
                    e.push(EmptyField {
                        record: name(&v.id),
                        field: "evidence.statement",
                    });
                }
                check_source(&v.id, &v.source, &mut e);
            }
        }
        for o in &self.obligations {
            for d in &o.depends_on {
                if d == &o.id {
                    e.push(SelfDependency(o.id.clone()));
                    continue;
                }
                match by_id.get(d.as_str()) {
                    None => e.push(UnknownDependency {
                        from: o.id.clone(),
                        to: d.clone(),
                    }),
                    Some(t) => {
                        if o.kind == ObligationKind::Specification
                            && t.kind == ObligationKind::Proof
                        {
                            e.push(SpecificationDependsOnProof {
                                spec: o.id.clone(),
                                proof: d.clone(),
                            });
                        }
                        if o.status == ObligationStatus::Closed
                            && t.status != ObligationStatus::Closed
                        {
                            e.push(ClosedWithOpenDependency {
                                id: o.id.clone(),
                                dep: d.clone(),
                            });
                        }
                    }
                }
            }
            if o.status == ObligationStatus::Closed {
                if !o
                    .evidence
                    .iter()
                    .any(|v| v.class == EvidenceClass::Established)
                {
                    e.push(ClosedWithoutEstablishedEvidence(o.id.clone()));
                }
                if o.reviewer_acceptance.as_deref().map_or(true, blank) {
                    e.push(ClosedWithoutReviewer(o.id.clone()));
                }
            }
        }
        if let Some(c) = self.find_cycle() {
            e.push(Cycle(c));
        }
        e.extend(graph::transitive_spec_to_proof(self));
        let mut seen = BTreeSet::new();
        for c in &self.clauses {
            if blank(&c.id) {
                e.push(EmptyField {
                    record: name(&c.id),
                    field: "id",
                });
            }
            if blank(&c.component) {
                e.push(EmptyField {
                    record: name(&c.id),
                    field: "component",
                });
            }
            if blank(&c.text) {
                e.push(EmptyField {
                    record: name(&c.id),
                    field: "text",
                });
            }
            if !seen.insert(c.id.as_str()) {
                e.push(DuplicateClause(c.id.clone()));
            }
            for s in &c.sources {
                check_source(&c.id, s, &mut e);
            }
            if c.class == ClauseClass::Established && c.sources.is_empty() {
                e.push(EstablishedClauseWithoutSource(c.id.clone()));
            }
            if c.class == ClauseClass::Proposed && c.approved_by.is_some() {
                e.push(ProposedClauseCarriesApproval(c.id.clone()));
            }
        }
        e.sort();
        e.dedup();
        e
    }

    /// First dependency cycle found by depth-first search in sorted id order,
    /// as a closed path `[a, .., a]`. Self-edges and unknown targets are
    /// reported by `validate` and skipped here.
    pub fn find_cycle(&self) -> Option<Vec<String>> {
        let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for o in &self.obligations {
            adj.entry(o.id.as_str()).or_default();
        }
        for o in &self.obligations {
            for d in &o.depends_on {
                if d != &o.id && adj.contains_key(d.as_str()) {
                    adj.get_mut(o.id.as_str())
                        .expect("present")
                        .push(d.as_str());
                }
            }
        }
        for v in adj.values_mut() {
            v.sort();
            v.dedup();
        }
        fn dfs<'a>(
            n: &'a str,
            adj: &BTreeMap<&'a str, Vec<&'a str>>,
            st: &mut BTreeMap<&'a str, u8>,
            stack: &mut Vec<&'a str>,
        ) -> Option<Vec<String>> {
            st.insert(n, 1);
            stack.push(n);
            if let Some(ns) = adj.get(n) {
                for &m in ns {
                    match st.get(m).copied().unwrap_or(0) {
                        1 => {
                            let p = stack.iter().position(|&x| x == m).expect("on stack");
                            let mut c: Vec<String> =
                                stack[p..].iter().map(|s| s.to_string()).collect();
                            c.push(m.to_string());
                            return Some(c);
                        }
                        0 => {
                            if let Some(c) = dfs(m, adj, st, stack) {
                                return Some(c);
                            }
                        }
                        _ => {}
                    }
                }
            }
            stack.pop();
            st.insert(n, 2);
            None
        }
        let mut st = BTreeMap::new();
        let mut stack = Vec::new();
        let keys: Vec<&str> = adj.keys().copied().collect();
        for k in keys {
            if st.get(k).copied().unwrap_or(0) == 0 {
                if let Some(c) = dfs(k, &adj, &mut st, &mut stack) {
                    return Some(c);
                }
            }
        }
        None
    }

    /// Evidence grouped by class; every class is present, possibly empty.
    pub fn evidence_by_class(&self) -> BTreeMap<EvidenceClass, Vec<&Evidence>> {
        let mut m: BTreeMap<EvidenceClass, Vec<&Evidence>> = BTreeMap::new();
        for c in [
            EvidenceClass::Established,
            EvidenceClass::Conditional,
            EvidenceClass::Unresolved,
        ] {
            m.insert(c, Vec::new());
        }
        for o in &self.obligations {
            for v in &o.evidence {
                m.entry(v.class).or_default().push(v);
            }
        }
        m
    }

    pub fn open_count(&self) -> usize {
        self.obligations
            .iter()
            .filter(|o| o.status == ObligationStatus::Open)
            .count()
    }
}
