use crate::{
    domain::{GenerationId, LeafOccurrence},
    math::{Probability, Rational},
};
use num_traits::One;
use std::collections::BTreeMap;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Accepted(u32),
    Exhausted,
    Unknown,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fault {
    Domain,
    Limit,
    Conflict,
    Terminal,
    Uncertain,
    Stale,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Registry {
    n: u32,
    cap: u32,
    used: BTreeMap<u32, (GenerationId, LeafOccurrence)>,
    terminal: bool,
    unknown: bool,
}
impl Registry {
    pub fn new(n: u32, cap: u32) -> Result<Self, Fault> {
        if n == 0 || cap == 0 {
            return Err(Fault::Domain);
        }
        Ok(Self {
            n,
            cap,
            used: BTreeMap::new(),
            terminal: false,
            unknown: false,
        })
    }
    pub fn restore(snapshot: &Self, authority: &Self) -> Result<Self, Fault> {
        if snapshot != authority {
            return Err(Fault::Stale);
        }
        Ok(authority.clone())
    }
    pub fn admit(
        &mut self,
        g: GenerationId,
        l: LeafOccurrence,
        known: bool,
        tape: &[u32],
    ) -> Result<Outcome, Fault> {
        if self.terminal {
            return Err(Fault::Terminal);
        }
        if self.unknown {
            return Err(Fault::Uncertain);
        }
        if !known {
            self.unknown = true;
            return Ok(Outcome::Unknown);
        }
        if tape.len() != self.cap as usize || tape.iter().any(|v| *v >= self.n) {
            return Err(Fault::Domain);
        }
        if self.used.values().any(|(a, b)| *a == g || *b == l) {
            return Err(Fault::Conflict);
        }
        for &v in tape {
            if let std::collections::btree_map::Entry::Vacant(cell) = self.used.entry(v) {
                cell.insert((g, l));
                return Ok(Outcome::Accepted(v));
            }
        }
        self.terminal = true;
        Ok(Outcome::Exhausted)
    }
}
pub fn completion(n: u32, k: u32, a: u32) -> Result<Probability, Fault> {
    if n == 0 || a == 0 || k > n {
        return Err(Fault::Domain);
    }
    if u64::from(k) * u64::from(a) > 4096 {
        return Err(Fault::Limit);
    }
    let mut c = Rational::one();
    for j in 0..k {
        let hit = Rational::new(j.into(), n.into());
        c *= Rational::one() - hit.pow(a as i32);
    }
    Probability::new(c).map_err(|_| Fault::Domain)
}
