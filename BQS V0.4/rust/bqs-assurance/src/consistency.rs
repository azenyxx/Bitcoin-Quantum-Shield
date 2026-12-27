//! Register consistency (E04): removals, duplicates, additions, changed
//! meaning and any status or evidence promotion against a baseline.

use crate::{canonical_register, EvidenceClass, Obligation, ObligationStatus, Register};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConsistencyIssue {
    Missing(String),
    Duplicate(String),
    Unexpected(String),
    KindChanged(String),
    TextChanged(String),
    DependenciesChanged(String),
    StatusPromoted(String),
    EvidenceRemoved {
        obligation: String,
        evidence: String,
    },
    EvidenceStrengthened {
        obligation: String,
        evidence: String,
        from: EvidenceClass,
        to: EvidenceClass,
    },
}

type Index<'a> = (BTreeMap<&'a str, &'a Obligation>, BTreeMap<&'a str, usize>);

fn index(r: &Register) -> Index<'_> {
    let (mut first, mut count) = (BTreeMap::new(), BTreeMap::new());
    for o in &r.obligations {
        first.entry(o.id.as_str()).or_insert(o);
        *count.entry(o.id.as_str()).or_insert(0usize) += 1;
    }
    (first, count)
}

pub fn compare_to_baseline(baseline: &Register, current: &Register) -> Vec<ConsistencyIssue> {
    use ConsistencyIssue::*;
    let (base, _) = index(baseline);
    let (cur, count) = index(current);
    let mut out = Vec::new();
    for (id, n) in &count {
        if *n > 1 {
            out.push(Duplicate(id.to_string()));
        }
        if !base.contains_key(id) {
            out.push(Unexpected(id.to_string()));
        }
    }
    for (id, b) in &base {
        let Some(c) = cur.get(id) else {
            out.push(Missing(id.to_string()));
            continue;
        };
        let id = id.to_string();
        if c.kind != b.kind {
            out.push(KindChanged(id.clone()));
        }
        if c.text != b.text {
            out.push(TextChanged(id.clone()));
        }
        let (mut bd, mut cd) = (b.depends_on.clone(), c.depends_on.clone());
        bd.sort();
        cd.sort();
        if bd != cd {
            out.push(DependenciesChanged(id.clone()));
        }
        if b.status == ObligationStatus::Open && c.status == ObligationStatus::Closed {
            out.push(StatusPromoted(id.clone()));
        }
        for be in &b.evidence {
            match c.evidence.iter().find(|ce| ce.id == be.id) {
                None => out.push(EvidenceRemoved {
                    obligation: id.clone(),
                    evidence: be.id.clone(),
                }),
                Some(ce) if ce.class < be.class => out.push(EvidenceStrengthened {
                    obligation: id.clone(),
                    evidence: be.id.clone(),
                    from: be.class,
                    to: ce.class,
                }),
                Some(_) => {}
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Comparison against the generated canonical register.
pub fn canonical_consistency(current: &Register) -> Vec<ConsistencyIssue> {
    compare_to_baseline(&canonical_register(), current)
}
