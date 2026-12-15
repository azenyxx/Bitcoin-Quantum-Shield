use crate::Error;
use num_bigint::{BigInt, BigUint};
use num_rational::BigRational;
use num_traits::{One, Signed, Zero};

pub type Rational = BigRational;
pub fn ratio(n: BigInt, d: BigInt) -> Result<Rational, Error> {
    if d.is_zero() {
        return Err(Error::ZeroDenominator);
    }
    Ok(Rational::new(n, d))
}

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Probability(Rational);
impl Probability {
    pub fn new(x: Rational) -> Result<Self, Error> {
        if x.denom() <= &BigInt::zero() {
            return Err(Error::Probability);
        }
        let x = Rational::new(x.numer().clone(), x.denom().clone());
        if x.is_negative() || x > Rational::one() {
            return Err(Error::Probability);
        }
        Ok(Self(x))
    }
    pub fn value(&self) -> &Rational {
        &self.0
    }
    pub fn below_half(&self) -> bool {
        self.0 < Rational::new(1.into(), 2.into())
    }
}
pub fn bounded_sum(x: &Probability, y: &Probability) -> Probability {
    Probability((&x.0 + &y.0).min(Rational::one()))
}
pub fn adverse_abort(completion: &Probability, bound: &Probability) -> Probability {
    Probability(Rational::one() - &completion.0 + &completion.0 * &bound.0)
}
/// Outward dyadic limits for the *uncapped* squared sum of square roots.
pub fn amplitude_square(
    a: &Probability,
    b: &Probability,
    bits: u32,
) -> Result<(Rational, Rational), Error> {
    if bits > 4096 {
        return Err(Error::Precision);
    }
    let product = &a.0 * &b.0;
    let scale = BigInt::one() << bits;
    let scaled = product * Rational::from_integer(&scale * &scale);
    let floor = scaled.to_integer().sqrt();
    let exact = Rational::from_integer(&floor * &floor) == scaled;
    let ceiling = if exact { floor.clone() } else { &floor + 1 };
    let base = &a.0 + &b.0;
    Ok((
        &base + Rational::new(&floor * 2, scale.clone()),
        base + Rational::new(ceiling * 2, scale),
    ))
}
pub fn hybrid(outer: &Probability, a: &Probability, b: &Probability, q: &BigUint) -> Rational {
    let factor = Rational::from_integer(BigInt::from(q.clone()) * 2);
    let amplitude = &a.0 + factor * &b.0;
    &outer.0 + &amplitude * &amplitude
}
