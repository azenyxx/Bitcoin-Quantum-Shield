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
    Cycle(Vec<Id>), UnsupportedPromotion(Id), Overflow,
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
        // Residual nodes include a cycle and may include its blocked descendants.
        return Err(Error::Cycle(waiting.into_iter().filter(|(_, n)| *n > 0).map(|(id, _)| id).collect()));
    }
    Ok((ordered, edges))
}
#[cfg(test)]
mod tests;
