//! Documentary dependency analysis (E02). Edges are documentary
//! dependencies; a path to a proof record says nothing about the proof.

use crate::{ObligationKind, Register, ValidationError};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// `Direct`: two records depend on each other. `Indirect`: three or more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CycleKind {
    Direct,
    Indirect,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum DependencyIssue {
    DuplicateIdentifier(String),
    UnknownDependency {
        from: String,
        to: String,
    },
    SelfDependency(String),
    /// One witness per strongly connected component: the shortest cycle
    /// through its smallest identifier, as a closed path `[a, .., a]`.
    Cycle {
        kind: CycleKind,
        path: Vec<String>,
    },
    /// Shortest path from a specification record to the nearest proof record.
    SpecificationToProof {
        spec: String,
        path: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyDiagnostics {
    pub issues: Vec<DependencyIssue>,
}

impl DependencyDiagnostics {
    pub fn is_clean(&self) -> bool {
        self.issues.is_empty()
    }
}

struct Graph<'a> {
    kind: BTreeMap<&'a str, ObligationKind>,
    adj: BTreeMap<&'a str, Vec<&'a str>>,
}

fn graph(r: &Register) -> Graph<'_> {
    let mut kind: BTreeMap<&str, ObligationKind> = BTreeMap::new();
    for o in &r.obligations {
        kind.entry(o.id.as_str()).or_insert(o.kind);
    }
    let mut adj: BTreeMap<&str, Vec<&str>> = kind.keys().map(|k| (*k, Vec::new())).collect();
    for o in &r.obligations {
        for d in &o.depends_on {
            if d != &o.id && kind.contains_key(d.as_str()) {
                adj.get_mut(o.id.as_str()).expect("node").push(d.as_str());
            }
        }
    }
    for v in adj.values_mut() {
        v.sort();
        v.dedup();
    }
    Graph { kind, adj }
}

fn reach<'a>(g: &Graph<'a>, s: &'a str) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    let mut stack: Vec<&'a str> = g.adj[s].clone();
    while let Some(u) = stack.pop() {
        if seen.insert(u) {
            stack.extend(g.adj[u].iter().copied());
        }
    }
    seen
}

fn shortest_cycle<'a>(g: &Graph<'a>, s: &'a str, scc: &BTreeSet<&'a str>) -> Vec<String> {
    let mut parent: BTreeMap<&'a str, &'a str> = BTreeMap::new();
    let mut queue: VecDeque<&'a str> = VecDeque::from([s]);
    while let Some(u) = queue.pop_front() {
        if u == s && parent.contains_key(s) {
            break;
        }
        for &n in &g.adj[u] {
            if scc.contains(n) && !parent.contains_key(n) {
                parent.insert(n, u);
                queue.push_back(n);
            }
        }
    }
    let mut path = vec![s];
    let mut cur = parent[s];
    while cur != s {
        path.push(cur);
        cur = parent[cur];
    }
    path.push(s);
    path.reverse();
    path.into_iter().map(String::from).collect()
}

fn nearest_proof<'a>(g: &Graph<'a>, s: &'a str) -> Option<Vec<String>> {
    let mut parent: BTreeMap<&'a str, &'a str> = BTreeMap::new();
    let mut seen: BTreeSet<&'a str> = BTreeSet::from([s]);
    let mut queue: VecDeque<&'a str> = VecDeque::from([s]);
    while let Some(u) = queue.pop_front() {
        for &n in &g.adj[u] {
            if !seen.insert(n) {
                continue;
            }
            parent.insert(n, u);
            if g.kind[n] == ObligationKind::Proof {
                let (mut path, mut cur) = (vec![n], n);
                while cur != s {
                    cur = parent[cur];
                    path.push(cur);
                }
                path.reverse();
                return Some(path.into_iter().map(String::from).collect());
            }
            queue.push_back(n);
        }
    }
    None
}

/// Specifications reaching a proof through two or more edges. Direct edges
/// keep the original `SpecificationDependsOnProof` variant.
pub(crate) fn transitive_spec_to_proof(r: &Register) -> Vec<ValidationError> {
    let g = graph(r);
    let mut out = Vec::new();
    for (&s, &k) in &g.kind {
        if k != ObligationKind::Specification {
            continue;
        }
        if let Some(path) = nearest_proof(&g, s) {
            if path.len() > 2 {
                out.push(ValidationError::SpecificationTransitivelyDependsOnProof {
                    spec: s.to_string(),
                    path,
                });
            }
        }
    }
    out
}

/// Full deterministic dependency diagnostics, sorted and de-duplicated.
pub fn dependency_diagnostics(r: &Register) -> DependencyDiagnostics {
    use DependencyIssue::*;
    let mut issues = Vec::new();
    let mut ids = BTreeSet::new();
    for o in &r.obligations {
        if !ids.insert(o.id.as_str()) {
            issues.push(DuplicateIdentifier(o.id.clone()));
        }
    }
    for o in &r.obligations {
        for d in &o.depends_on {
            if d == &o.id {
                issues.push(SelfDependency(o.id.clone()));
            } else if !ids.contains(d.as_str()) {
                issues.push(UnknownDependency {
                    from: o.id.clone(),
                    to: d.clone(),
                });
            }
        }
    }
    let g = graph(r);
    let reach_of: BTreeMap<&str, BTreeSet<&str>> =
        g.adj.keys().map(|&k| (k, reach(&g, k))).collect();
    let mut done: BTreeSet<&str> = BTreeSet::new();
    for (&s, rs) in &reach_of {
        if done.contains(s) || !rs.contains(s) {
            continue;
        }
        let scc: BTreeSet<&str> = rs
            .iter()
            .copied()
            .filter(|t| reach_of[t].contains(s))
            .collect();
        done.extend(scc.iter().copied());
        let path = shortest_cycle(&g, s, &scc);
        let kind = if path.len() == 3 {
            CycleKind::Direct
        } else {
            CycleKind::Indirect
        };
        issues.push(Cycle { kind, path });
    }
    for (&s, &k) in &g.kind {
        if k == ObligationKind::Specification {
            if let Some(path) = nearest_proof(&g, s) {
                issues.push(SpecificationToProof {
                    spec: s.to_string(),
                    path,
                });
            }
        }
    }
    issues.sort();
    issues.dedup();
    DependencyDiagnostics { issues }
}
