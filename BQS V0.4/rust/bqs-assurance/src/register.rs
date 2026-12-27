//! Native side of the register integration (ASSURANCE-003, E02).
//!
//! `tools/register_adapter.py` uses Python's `json` module to convert the JSON
//! register into `BQS-REGISTER-NORMALIZED/1`, so JSON formatting cannot affect
//! the result. This module parses that line format natively and compares it
//! with Rust records. It is not a JSON parser.

use crate::{ObligationKind, ObligationStatus, Register};
use std::collections::BTreeMap;

pub const HEADER: &str = "BQS-REGISTER-NORMALIZED/1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisterEntry {
    pub id: String,
    pub kind: ObligationKind,
    pub open: bool,
    pub depends_on: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NormalizedError {
    MissingHeader,
    BadHeader(String),
    BadLine { line: usize, reason: String },
    CountMismatch { declared: usize, found: usize },
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum RegisterIssue {
    /// In the reference, absent from the Rust records.
    Missing(String),
    Duplicate(String),
    DuplicateInReference(String),
    /// In the Rust records, absent from the reference.
    Unexpected(String),
    KindInconsistent(String),
    StatusInconsistent(String),
    DependencyInconsistent(String),
}

fn kind(s: &str) -> Option<ObligationKind> {
    match s {
        "specification" => Some(ObligationKind::Specification),
        "decision" => Some(ObligationKind::Decision),
        "proof" => Some(ObligationKind::Proof),
        "implementation layer" => Some(ObligationKind::ImplementationLayer),
        _ => None,
    }
}

/// Parses adapter output; any deviation from the format is an explicit error.
pub fn parse_normalized(text: &str) -> Result<Vec<RegisterEntry>, NormalizedError> {
    let mut lines = text.lines().enumerate();
    let (_, head) = lines.next().ok_or(NormalizedError::MissingHeader)?;
    let declared = head
        .strip_prefix(HEADER)
        .and_then(|r| r.strip_prefix(" count="))
        .and_then(|n| n.parse::<usize>().ok())
        .ok_or_else(|| NormalizedError::BadHeader(head.to_string()))?;
    let mut out = Vec::new();
    for (i, l) in lines {
        let bad = |reason: String| NormalizedError::BadLine {
            line: i + 1,
            reason,
        };
        if l.starts_with("SOURCE ") {
            continue;
        }
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() != 5 || f[0] != "OBLIGATION" || f[1].is_empty() {
            return Err(bad(
                "expected OBLIGATION, id, kind, status, dependencies".into()
            ));
        }
        let k = kind(f[2]).ok_or_else(|| bad(format!("unknown kind {}", f[2])))?;
        let open = match f[3] {
            "OPEN" => true,
            "NOT-OPEN" => false,
            other => return Err(bad(format!("unknown status {other}"))),
        };
        let mut deps: Vec<String> = if f[4].is_empty() {
            Vec::new()
        } else {
            f[4].split(',').map(String::from).collect()
        };
        deps.sort();
        out.push(RegisterEntry {
            id: f[1].to_string(),
            kind: k,
            open,
            depends_on: deps,
        });
    }
    if out.len() != declared {
        return Err(NormalizedError::CountMismatch {
            declared,
            found: out.len(),
        });
    }
    Ok(out)
}

/// Sorted, de-duplicated structural differences between reference and records.
pub fn compare(reference: &[RegisterEntry], r: &Register) -> Vec<RegisterIssue> {
    use RegisterIssue::*;
    let mut out = Vec::new();
    let mut refs: BTreeMap<&str, &RegisterEntry> = BTreeMap::new();
    for e in reference {
        if refs.insert(e.id.as_str(), e).is_some() {
            out.push(DuplicateInReference(e.id.clone()));
        }
    }
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for o in &r.obligations {
        *seen.entry(o.id.as_str()).or_default() += 1;
    }
    for (id, n) in &seen {
        if *n > 1 {
            out.push(Duplicate(id.to_string()));
        }
        if !refs.contains_key(id) {
            out.push(Unexpected(id.to_string()));
        }
    }
    for (id, e) in &refs {
        let Some(o) = r.obligations.iter().find(|o| o.id == *id) else {
            out.push(Missing(id.to_string()));
            continue;
        };
        if o.kind != e.kind {
            out.push(KindInconsistent(id.to_string()));
        }
        if (o.status == ObligationStatus::Open) != e.open {
            out.push(StatusInconsistent(id.to_string()));
        }
        let mut d = o.depends_on.clone();
        d.sort();
        if d != e.depends_on {
            out.push(DependencyInconsistent(id.to_string()));
        }
    }
    out.sort();
    out.dedup();
    out
}
