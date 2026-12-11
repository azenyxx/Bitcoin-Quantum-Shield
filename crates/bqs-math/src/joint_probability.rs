//! Exact finite bivariate joint distributions (CP12.3).
//!
//! Cells are `(x, y, weight)` triples with exact rational weights. Inputs follow the
//! `finite_probability` representation contract: any non-zero denominator is accepted and
//! canonicalized before comparison or arithmetic; a zero denominator is rejected.
//!
//! Zero-mass convention: the X-support (Y-support) is the set of x (y) values occurring in at
//! least one listed cell. A pair of supported values that is not listed is an absent cell
//! with mass exactly zero. Values outside the supports are unknown and rejected.
//! All iteration is in ascending (x, y) order. No floating point is used.
use crate::finite_probability::{Distribution, DistributionError, Outcome};
use crate::math::Rational;
use num_traits::{One, Signed, Zero};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JointError {
    Empty,
    DuplicatePair(Outcome, Outcome),
    NegativeWeight(Outcome, Outcome),
    NotNormalized,
    UnknownX(Outcome),
    UnknownY(Outcome),
    ZeroMassCondition,
    /// Errors from the underlying univariate library (including `MalformedRational`).
    Distribution(DistributionError),
}
impl From<DistributionError> for JointError {
    fn from(e: DistributionError) -> Self {
        Self::Distribution(e)
    }
}
use JointError as E;

/// Same contract as `finite_probability`: reject a zero denominator, then canonicalize.
fn canonical(x: &Rational) -> Result<Rational, JointError> {
    if x.denom().is_zero() {
        return Err(E::Distribution(DistributionError::MalformedRational));
    }
    Ok(Rational::new(x.numer().clone(), x.denom().clone()))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Joint {
    cells: BTreeMap<(Outcome, Outcome), Rational>,
    xs: BTreeSet<Outcome>,
    ys: BTreeSet<Outcome>,
}

impl Joint {
    /// Rejects empty input, malformed rationals, negative weights, repeated pairs and total ≠ 1.
    pub fn new(cells: &[(Outcome, Outcome, Rational)]) -> Result<Self, JointError> {
        if cells.is_empty() {
            return Err(E::Empty);
        }
        let mut map = BTreeMap::new();
        for (x, y, w) in cells {
            let w = canonical(w)?;
            if w.is_negative() {
                return Err(E::NegativeWeight(*x, *y));
            }
            if map.insert((*x, *y), w).is_some() {
                return Err(E::DuplicatePair(*x, *y));
            }
        }
        if map.values().fold(Rational::zero(), |a, w| a + w) != Rational::one() {
            return Err(E::NotNormalized);
        }
        let xs = map.keys().map(|k| k.0).collect();
        let ys = map.keys().map(|k| k.1).collect();
        Ok(Self { cells: map, xs, ys })
    }

    pub fn x_support(&self) -> Vec<Outcome> {
        self.xs.iter().copied().collect()
    }

    pub fn y_support(&self) -> Vec<Outcome> {
        self.ys.iter().copied().collect()
    }

    fn cell(&self, x: Outcome, y: Outcome) -> Rational {
        self.cells
            .get(&(x, y))
            .cloned()
            .unwrap_or_else(Rational::zero)
    }

    fn mass_x(&self, x: Outcome) -> Rational {
        self.ys
            .iter()
            .fold(Rational::zero(), |a, y| a + self.cell(x, *y))
    }

    fn mass_y(&self, y: Outcome) -> Rational {
        self.xs
            .iter()
            .fold(Rational::zero(), |a, x| a + self.cell(*x, y))
    }

    /// Joint mass of (x, y); absent cells of supported values have mass zero.
    pub fn weight(&self, x: Outcome, y: Outcome) -> Result<Rational, JointError> {
        if !self.xs.contains(&x) {
            return Err(E::UnknownX(x));
        }
        if !self.ys.contains(&y) {
            return Err(E::UnknownY(y));
        }
        Ok(self.cell(x, y))
    }

    pub fn marginal_x(&self) -> Result<Distribution, JointError> {
        let w: Vec<_> = self.xs.iter().map(|x| (*x, self.mass_x(*x))).collect();
        Ok(Distribution::new(&w)?)
    }

    pub fn marginal_y(&self) -> Result<Distribution, JointError> {
        let w: Vec<_> = self.ys.iter().map(|y| (*y, self.mass_y(*y))).collect();
        Ok(Distribution::new(&w)?)
    }

    /// Distribution of Y given X = x, over the whole Y-support; P(X = x) must be positive.
    pub fn conditional_y_given_x(&self, x: Outcome) -> Result<Distribution, JointError> {
        if !self.xs.contains(&x) {
            return Err(E::UnknownX(x));
        }
        let px = self.mass_x(x);
        if px.is_zero() {
            return Err(E::ZeroMassCondition);
        }
        let w: Vec<_> = self
            .ys
            .iter()
            .map(|y| (*y, self.cell(x, *y) / &px))
            .collect();
        Ok(Distribution::new(&w)?)
    }

    /// Distribution of X given Y = y, over the whole X-support; P(Y = y) must be positive.
    pub fn conditional_x_given_y(&self, y: Outcome) -> Result<Distribution, JointError> {
        if !self.ys.contains(&y) {
            return Err(E::UnknownY(y));
        }
        let py = self.mass_y(y);
        if py.is_zero() {
            return Err(E::ZeroMassCondition);
        }
        let w: Vec<_> = self
            .xs
            .iter()
            .map(|x| (*x, self.cell(*x, y) / &py))
            .collect();
        Ok(Distribution::new(&w)?)
    }

    /// Exact check of P(x, y) = P(x)·P(y) for every pair of supported values.
    pub fn is_independent(&self) -> bool {
        self.xs.iter().all(|x| {
            self.ys
                .iter()
                .all(|y| self.cell(*x, *y) == self.mass_x(*x) * self.mass_y(*y))
        })
    }

    /// Cov[f(X), g(Y)] = E[f g] − E[f]·E[g] for bounded f on the X-support and g on the
    /// Y-support; values and bounds are validated as in `Distribution::expectation`.
    pub fn covariance(
        &self,
        f: &BTreeMap<Outcome, Rational>,
        f_bounds: (&Rational, &Rational),
        g: &BTreeMap<Outcome, Rational>,
        g_bounds: (&Rational, &Rational),
    ) -> Result<Rational, JointError> {
        let ef = self.marginal_x()?.expectation(f, f_bounds.0, f_bounds.1)?;
        let eg = self.marginal_y()?.expectation(g, g_bounds.0, g_bounds.1)?;
        let mut efg = Rational::zero();
        for ((x, y), w) in &self.cells {
            efg += w * (canonical(&f[x])? * canonical(&g[y])?);
        }
        Ok(efg - ef * eg)
    }
}
