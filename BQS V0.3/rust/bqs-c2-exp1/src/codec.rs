//! Rank codec over D = {x in [0,1023]^53 : sum x = 27,109}.
//! Lexicographic order with x_0 most significant (CONV-4), zero-based ranks.
use crate::Reject;
use crate::big::Rank;
use std::sync::OnceLock;

/// Number of coordinates.
pub const N: usize = 53;
/// Digit radix (digits 0..=1023).
pub const RADIX: usize = 1024;
/// Required digit sum.
pub const SUM: usize = 27_109;
/// One element of D.
pub type Digits = [u16; N];

/// Counting table: entry (k, s) = number of length-k vectors with sum s.
pub struct Codec {
    table: Vec<Rank>,
}

impl Codec {
    fn at(&self, k: usize, s: usize) -> &Rank {
        &self.table[k * (SUM + 1) + s]
    }

    /// Builds the table with checked arithmetic.
    pub fn build() -> Result<Codec, Reject> {
        let w = SUM + 1;
        let mut table = vec![Rank::ZERO; (N + 1) * w];
        table[0] = Rank::from_u64(1);
        for k in 1..=N {
            let mut run = Rank::ZERO;
            for s in 0..=SUM {
                run = run.checked_add(&table[(k - 1) * w + s])?;
                if s >= RADIX {
                    run = run.checked_sub(&table[(k - 1) * w + s - RADIX])?;
                }
                table[k * w + s] = run;
            }
        }
        Ok(Codec { table })
    }

    /// Process-wide table (about 105 MB), built once.
    pub fn global() -> &'static Codec {
        static CODEC: OnceLock<Codec> = OnceLock::new();
        CODEC.get_or_init(|| Codec::build().expect("|D| < 2^576, checked by tests"))
    }

    /// |D|.
    pub fn domain_size(&self) -> Rank {
        *self.at(N, SUM)
    }

    /// Digits of rank `r`; rejects `r >= |D|`.
    pub fn unrank(&self, r: &Rank) -> Result<Digits, Reject> {
        if *r >= self.domain_size() {
            return Err(Reject::RankRange);
        }
        let mut r = *r;
        let mut x = [0u16; N];
        let mut rem = SUM;
        for (j, xj) in x.iter_mut().enumerate() {
            let mut d = 0usize;
            loop {
                if d >= RADIX || d > rem {
                    return Err(Reject::RankRange);
                }
                let c = self.at(N - 1 - j, rem - d);
                if r < *c {
                    break;
                }
                r = r.checked_sub(c)?;
                d += 1;
            }
            *xj = u16::try_from(d).map_err(|_| Reject::Digits)?;
            rem -= d;
        }
        if rem != 0 {
            return Err(Reject::RankRange);
        }
        Ok(x)
    }

    /// Rank of `x`; rejects vectors outside D.
    pub fn rank(&self, x: &Digits) -> Result<Rank, Reject> {
        let mut r = Rank::ZERO;
        let mut rem = SUM;
        for (j, xj) in x.iter().enumerate() {
            let xj = usize::from(*xj);
            if xj >= RADIX || xj > rem {
                return Err(Reject::Digits);
            }
            for d in 0..xj {
                r = r.checked_add(self.at(N - 1 - j, rem - d))?;
            }
            rem -= xj;
        }
        if rem != 0 {
            return Err(Reject::Digits);
        }
        Ok(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from_decimal(s: &str) -> Rank {
        let mut v = Rank::ZERO;
        for c in s.bytes() {
            let mut t = Rank::ZERO;
            for _ in 0..10 {
                t = t.checked_add(&v).unwrap();
            }
            v = t.checked_add(&Rank::from_u64(u64::from(c - b'0'))).unwrap();
        }
        v
    }

    #[test]
    fn domain_and_extremes() {
        let c = Codec::global();
        let size = c.domain_size();
        assert_eq!(size.bit_len(), 518);
        let native006 = "649722699833122080833408025354083497095864337016127637541944414700625236475404634420083682666381013325371384994402109137701272142261240749990001004072861696";
        assert_eq!(size, from_decimal(native006));
        let lo = c.unrank(&Rank::ZERO).unwrap();
        let hi = c
            .unrank(&size.checked_sub(&Rank::from_u64(1)).unwrap())
            .unwrap();
        for j in 0..N {
            let (l, h) = if j < 26 {
                (0, 1023)
            } else if j == 26 {
                (511, 511)
            } else {
                (1023, 0)
            };
            assert_eq!((lo[j], hi[j]), (l, h));
        }
        assert_eq!(c.unrank(&size), Err(Reject::RankRange));
    }

    #[test]
    fn round_trip_and_invalid_digits() {
        let c = Codec::global();
        for seed in [1u64, 0xdead_beef, u64::MAX] {
            let r = Rank([seed, seed.rotate_left(7), seed ^ 0x55, 3, 0, 9, 0, 0, 0]);
            let x = c.unrank(&r).unwrap();
            assert_eq!(x.iter().map(|d| usize::from(*d)).sum::<usize>(), SUM);
            assert_eq!(c.rank(&x).unwrap(), r);
        }
        let mut bad = c.unrank(&Rank::ZERO).unwrap();
        bad[0] = 1;
        assert_eq!(c.rank(&bad), Err(Reject::Digits));
        bad[0] = 1024;
        assert_eq!(c.rank(&bad), Err(Reject::Digits));
    }
}
