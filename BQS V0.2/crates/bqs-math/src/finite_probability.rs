//! Exact finite discrete probability distributions (CP12.1; input validation and
//! exact operations added in CP12.2).
//!
//! Rational representation contract: an input `Rational` may use any representation
//! with a non-zero denominator, including raw (`Ratio::new_raw`) non-reduced values and
//! negative denominators. Every input is checked before any comparison or arithmetic; a
//! zero denominator is rejected with `MalformedRational`. Stored and returned values are
//! canonical (reduced, positive denominator). Nothing is silently normalized: weights
//! must sum to exactly one. No floating point is used.
//!
//! `support()` lists every registered outcome, including zero-mass outcomes;
//! `positive_support()` lists only outcomes of positive mass.
use crate::math::{Probability, Rational};
use num_bigint::BigInt;
use num_traits::{One, Signed, Zero};
use std::collections::{BTreeMap, BTreeSet};

pub type Outcome = u32;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DistributionError {
    Empty,
    DuplicateOutcome(Outcome),
    NegativeWeight(Outcome),
    NotNormalized,
    UnknownOutcome(Outcome),
    ZeroMassCondition,
    MissingValue(Outcome),
    ValueOutOfBounds(Outcome),
    InvalidBounds,
    InvalidProbability,
    Overflow,
    /// A rational input with a zero denominator (CP12.2).
    MalformedRational,
    /// A registered outcome has no image under the supplied mapping (CP12.2).
    MissingMapping(Outcome),
    /// One outcome is mapped to two different images (CP12.2).
    InconsistentMapping(Outcome),
}
use DistributionError as E;

/// Validates and canonicalizes a rational input before any comparison or arithmetic.
fn canonical(x: &Rational) -> Result<Rational, DistributionError> {
    if x.denom().is_zero() {
        return Err(E::MalformedRational);
    }
    Ok(Rational::new(x.numer().clone(), x.denom().clone()))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Distribution {
    weights: BTreeMap<Outcome, Rational>,
}

impl Distribution {
    /// Exact weights. Rejects empty input, malformed rationals, repeated outcomes,
    /// negative weights and total ≠ 1.
    pub fn new(weights: &[(Outcome, Rational)]) -> Result<Self, DistributionError> {
        if weights.is_empty() {
            return Err(E::Empty);
        }
        let mut map = BTreeMap::new();
        for (o, w) in weights {
            let w = canonical(w)?;
            if w.is_negative() {
                return Err(E::NegativeWeight(*o));
            }
            if map.insert(*o, w).is_some() {
                return Err(E::DuplicateOutcome(*o));
            }
        }
        let total = map.values().fold(Rational::zero(), |a, w| a + w);
        if total != Rational::one() {
            return Err(E::NotNormalized);
        }
        Ok(Self { weights: map })
    }

    /// Explicit construction from integer counts: weight = count / Σ counts.
    /// The total uses checked `u64` addition; overflow and a zero total are errors.
    pub fn from_counts(counts: &[(Outcome, u64)]) -> Result<Self, DistributionError> {
        if counts.is_empty() {
            return Err(E::Empty);
        }
        let mut total: u64 = 0;
        for (_, c) in counts {
            total = total.checked_add(*c).ok_or(E::Overflow)?;
        }
        if total == 0 {
            return Err(E::NotNormalized);
        }
        let d = BigInt::from(total);
        let weights: Vec<_> = counts
            .iter()
            .map(|(o, c)| (*o, Rational::new(BigInt::from(*c), d.clone())))
            .collect();
        Self::new(&weights)
    }

    /// All registered outcomes, including zero-mass outcomes.
    pub fn support(&self) -> Vec<Outcome> {
        self.weights.keys().copied().collect()
    }

    /// Registered outcomes with strictly positive mass.
    pub fn positive_support(&self) -> Vec<Outcome> {
        self.weights
            .iter()
            .filter(|(_, w)| w.is_positive())
            .map(|(o, _)| *o)
            .collect()
    }

    pub fn weight(&self, o: Outcome) -> Result<&Rational, DistributionError> {
        self.weights.get(&o).ok_or(E::UnknownOutcome(o))
    }

    fn subset(&self, members: &[Outcome]) -> Result<BTreeSet<Outcome>, DistributionError> {
        let mut set = BTreeSet::new();
        for m in members {
            if !self.weights.contains_key(m) {
                return Err(E::UnknownOutcome(*m));
            }
            if !set.insert(*m) {
                return Err(E::DuplicateOutcome(*m));
            }
        }
        Ok(set)
    }

    fn mass(&self, set: &BTreeSet<Outcome>) -> Rational {
        set.iter()
            .fold(Rational::zero(), |a, o| a + &self.weights[o])
    }

    /// Exact probability of a subset of the support.
    pub fn probability(&self, members: &[Outcome]) -> Result<Probability, DistributionError> {
        let set = self.subset(members)?;
        Probability::new(self.mass(&set)).map_err(|_| E::InvalidProbability)
    }

    /// Support outcomes not in `members`.
    pub fn complement(&self, members: &[Outcome]) -> Result<Vec<Outcome>, DistributionError> {
        let set = self.subset(members)?;
        Ok(self
            .weights
            .keys()
            .filter(|o| !set.contains(o))
            .copied()
            .collect())
    }

    /// P(A | C); a condition of zero mass is rejected.
    pub fn conditional(
        &self,
        a: &[Outcome],
        c: &[Outcome],
    ) -> Result<Probability, DistributionError> {
        let (a, c) = (self.subset(a)?, self.subset(c)?);
        let pc = self.mass(&c);
        if pc.is_zero() {
            return Err(E::ZeroMassCondition);
        }
        let joint: BTreeSet<Outcome> = a.intersection(&c).copied().collect();
        Probability::new(self.mass(&joint) / pc).map_err(|_| E::InvalidProbability)
    }

    /// The distribution conditioned on a positive-mass subset C (outcomes of C only).
    pub fn conditional_distribution(&self, c: &[Outcome]) -> Result<Self, DistributionError> {
        let c = self.subset(c)?;
        let pc = self.mass(&c);
        if pc.is_zero() {
            return Err(E::ZeroMassCondition);
        }
        let weights: Vec<_> = c.iter().map(|o| (*o, &self.weights[o] / &pc)).collect();
        Self::new(&weights)
    }

    /// Validated, canonical values of `f` on the whole support within `[lower, upper]`.
    fn values(
        &self,
        f: &BTreeMap<Outcome, Rational>,
        lower: &Rational,
        upper: &Rational,
    ) -> Result<BTreeMap<Outcome, Rational>, DistributionError> {
        let (lower, upper) = (canonical(lower)?, canonical(upper)?);
        if lower > upper {
            return Err(E::InvalidBounds);
        }
        if let Some(k) = f.keys().find(|k| !self.weights.contains_key(k)) {
            return Err(E::UnknownOutcome(*k));
        }
        let mut out = BTreeMap::new();
        for o in self.weights.keys() {
            let x = canonical(f.get(o).ok_or(E::MissingValue(*o))?)?;
            if x < lower || x > upper {
                return Err(E::ValueOutOfBounds(*o));
            }
            out.insert(*o, x);
        }
        Ok(out)
    }

    /// E[f] for a function defined on the whole support with values in `[lower, upper]`.
    pub fn expectation(
        &self,
        f: &BTreeMap<Outcome, Rational>,
        lower: &Rational,
        upper: &Rational,
    ) -> Result<Rational, DistributionError> {
        let v = self.values(f, lower, upper)?;
        Ok(self
            .weights
            .iter()
            .fold(Rational::zero(), |a, (o, w)| a + w * &v[o]))
    }

    /// Var[f] = E[(f − E[f])²], exact, under the same validation as `expectation`.
    pub fn variance(
        &self,
        f: &BTreeMap<Outcome, Rational>,
        lower: &Rational,
        upper: &Rational,
    ) -> Result<Rational, DistributionError> {
        let v = self.values(f, lower, upper)?;
        let mu = self
            .weights
            .iter()
            .fold(Rational::zero(), |a, (o, w)| a + w * &v[o]);
        Ok(self.weights.iter().fold(Rational::zero(), |a, (o, w)| {
            let d = &v[o] - &mu;
            a + w * (&d * &d)
        }))
    }

    /// Pushforward under a deterministic mapping given as (outcome, image) pairs.
    /// Every registered outcome must be mapped exactly once.
    pub fn marginal(&self, mapping: &[(Outcome, Outcome)]) -> Result<Self, DistributionError> {
        let mut map = BTreeMap::new();
        for (from, to) in mapping {
            if !self.weights.contains_key(from) {
                return Err(E::UnknownOutcome(*from));
            }
            match map.insert(*from, *to) {
                Some(prev) if prev == *to => return Err(E::DuplicateOutcome(*from)),
                Some(_) => return Err(E::InconsistentMapping(*from)),
                None => {}
            }
        }
        let mut out: BTreeMap<Outcome, Rational> = BTreeMap::new();
        for (o, w) in &self.weights {
            let to = *map.get(o).ok_or(E::MissingMapping(*o))?;
            let cur = out.remove(&to).unwrap_or_else(Rational::zero);
            out.insert(to, cur + w);
        }
        Self::new(&out.into_iter().collect::<Vec<_>>())
    }
}
