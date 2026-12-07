//! Synthetic CP5 evidence checker. No authoritative registry writes.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Id(pub u32);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind { Implementation, Regression, Arithmetic, Mathematical }
#[derive(Debug)]
pub struct Record {
    pub id: Id,
    pub kind: Kind,
    pub evidence: String,
    pub dependencies: Vec<Id>,
    pub requests_qualification: bool,
}
#[derive(Debug, PartialEq)]
pub enum Error {
    Duplicate(Id), MissingEvidence(Id), MissingDependency(Id), InvalidReference(Id, Id),
    Cycle { groups: Vec<Vec<Id>>, blocked: Vec<Id> }, UnsupportedPromotion(Id), Overflow,
}
fn add(count: usize, amount: usize) -> Result<usize, Error> {
    count.checked_add(amount).ok_or(Error::Overflow)
}
pub fn verify(records: &[Record]) -> Result<(Vec<(Id, Kind)>, usize), Error> {
    let mut graph = BTreeMap::new();
    for r in records {
        if graph.insert(r.id, r).is_some() { return Err(Error::Duplicate(r.id)); }
    }
    let mut waiting = BTreeMap::new();
    let mut dependents: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
    let mut ready = BTreeSet::new();
    let mut edges = 0;
    for (&id, r) in &graph {
        if r.evidence.trim().is_empty() { return Err(Error::MissingEvidence(id)); }
        if r.requests_qualification { return Err(Error::UnsupportedPromotion(id)); }
        let deps: BTreeSet<_> = r.dependencies.iter().copied().collect();
        if r.kind == Kind::Regression && deps.is_empty() { return Err(Error::MissingDependency(id)); }
        for &dep in &deps {
            if !graph.contains_key(&dep) { return Err(Error::InvalidReference(id, dep)); }
            dependents.entry(dep).or_default().push(id);
        }
        edges = add(edges, deps.len())?;
        waiting.insert(id, deps.len());
        if deps.is_empty() { ready.insert(id); }
    }
    let mut ordered = Vec::new();
    while let Some(&id) = ready.iter().next() {
        ready.remove(&id);
        ordered.push((id, graph[&id].kind));
        for child in dependents.get(&id).into_iter().flatten() {
            let n = waiting.get_mut(child).expect("indexed dependency");
            *n = n.checked_sub(1).ok_or(Error::Overflow)?;
            if *n == 0 { ready.insert(*child); }
        }
    }
    if ordered.len() != graph.len() {
        let residual: BTreeSet<_> = waiting.into_iter()
            .filter(|(_, count)| *count > 0).map(|(id, _)| id).collect();
        // Kosaraju on the residual graph. Explicit stacks avoid recursion limits.
        let mut seen = BTreeSet::new();
        let mut finish = Vec::new();
        for &root in &residual {
            let mut stack = vec![(root, false)];
            while let Some((id, exiting)) = stack.pop() {
                if exiting {
                    finish.push(id);
                } else if seen.insert(id) {
                    stack.push((id, true));
                    for &next in &graph[&id].dependencies {
                        if residual.contains(&next) { stack.push((next, false)); }
                    }
                }
            }
        }
        seen.clear();
        let mut groups = Vec::new();
        let mut blocked = Vec::new();
        for root in finish.into_iter().rev() {
            if !seen.insert(root) { continue; }
            let mut group = Vec::new();
            let mut stack = vec![root];
            while let Some(id) = stack.pop() {
                group.push(id);
                for &next in dependents.get(&id).into_iter().flatten() {
                    if residual.contains(&next) && seen.insert(next) { stack.push(next); }
                }
            }
            if group.len() > 1 || graph[&root].dependencies.contains(&root) {
                group.sort_unstable();
                groups.push(group);
            } else {
                blocked.push(root);
            }
        }
        groups.sort_unstable();
        blocked.sort_unstable();
        return Err(Error::Cycle { groups, blocked });
    }
    Ok((ordered, edges))
}
#[cfg(test)]
mod tests;
