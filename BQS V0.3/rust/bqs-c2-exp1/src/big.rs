//! Fixed-width unsigned integer: nine little-endian u64 limbs (576 bits), checked arithmetic only.
use crate::Reject;
use std::cmp::Ordering;

/// Number of 64-bit limbs.
pub const LIMBS: usize = 9;
/// Width in bytes.
pub const BYTES: usize = 8 * LIMBS;

/// Unsigned 576-bit value used for ranks and domain counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rank(pub [u64; LIMBS]);

impl Rank {
    /// Zero.
    pub const ZERO: Rank = Rank([0; LIMBS]);

    /// Value of a single u64.
    pub fn from_u64(v: u64) -> Rank {
        let mut r = Rank::ZERO;
        r.0[0] = v;
        r
    }

    /// `self + o`, rejecting a carry out of the top limb.
    pub fn checked_add(&self, o: &Rank) -> Result<Rank, Reject> {
        let mut out = [0u64; LIMBS];
        let mut carry = false;
        for ((slot, a), b) in out.iter_mut().zip(self.0.iter()).zip(o.0.iter()) {
            let (s1, c1) = a.overflowing_add(*b);
            let (s2, c2) = s1.overflowing_add(u64::from(carry));
            *slot = s2;
            carry = c1 || c2;
        }
        if carry {
            Err(Reject::Overflow)
        } else {
            Ok(Rank(out))
        }
    }

    /// `self - o`, rejecting a borrow out of the top limb.
    pub fn checked_sub(&self, o: &Rank) -> Result<Rank, Reject> {
        let mut out = [0u64; LIMBS];
        let mut borrow = false;
        for ((slot, a), b) in out.iter_mut().zip(self.0.iter()).zip(o.0.iter()) {
            let (d1, b1) = a.overflowing_sub(*b);
            let (d2, b2) = d1.overflowing_sub(u64::from(borrow));
            *slot = d2;
            borrow = b1 || b2;
        }
        if borrow {
            Err(Reject::Overflow)
        } else {
            Ok(Rank(out))
        }
    }

    /// Big-endian bytes (byte 0 most significant, CONV-2/CONV-3), at most 72 bytes.
    pub fn from_be_bytes(b: &[u8]) -> Result<Rank, Reject> {
        if b.len() > BYTES {
            return Err(Reject::Width {
                max: BYTES,
                got: b.len(),
            });
        }
        let mut r = Rank::ZERO;
        for (k, byte) in b.iter().rev().enumerate() {
            r.0[k / 8] |= u64::from(*byte) << (8 * (k % 8));
        }
        Ok(r)
    }

    /// Exactly `n` big-endian bytes; rejects values that need more than `n` bytes.
    pub fn to_be_bytes(&self, n: usize) -> Result<Vec<u8>, Reject> {
        let need = self.bit_len().div_ceil(8) as usize;
        if n > BYTES || need > n {
            return Err(Reject::Width { max: n, got: need });
        }
        let mut out = vec![0u8; n];
        for (k, slot) in out.iter_mut().rev().enumerate() {
            *slot = (self.0[k / 8] >> (8 * (k % 8))) as u8;
        }
        Ok(out)
    }

    /// Number of significant bits.
    pub fn bit_len(&self) -> u32 {
        for (i, limb) in self.0.iter().enumerate().rev() {
            if *limb != 0 {
                return 64 * i as u32 + 64 - limb.leading_zeros();
            }
        }
        0
    }
}

impl Ord for Rank {
    fn cmp(&self, o: &Self) -> Ordering {
        for (a, b) in self.0.iter().rev().zip(o.0.iter().rev()) {
            match a.cmp(b) {
                Ordering::Equal => continue,
                other => return other,
            }
        }
        Ordering::Equal
    }
}

impl PartialOrd for Rank {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carry_borrow_and_bytes() {
        let max = Rank([u64::MAX; LIMBS]);
        assert_eq!(max.checked_add(&Rank::from_u64(1)), Err(Reject::Overflow));
        assert_eq!(
            Rank::ZERO.checked_sub(&Rank::from_u64(1)),
            Err(Reject::Overflow)
        );
        let a = Rank([u64::MAX, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            a.checked_add(&Rank::from_u64(1)).unwrap(),
            Rank([0, 1, 0, 0, 0, 0, 0, 0, 0])
        );
        let b = Rank::from_be_bytes(&[0x01, 0x02, 0x03]).unwrap();
        assert_eq!(b, Rank::from_u64(0x010203));
        assert_eq!(b.to_be_bytes(4).unwrap(), vec![0, 1, 2, 3]);
        assert!(b.to_be_bytes(2).is_err());
        assert!(Rank::from_be_bytes(&[0u8; 73]).is_err());
        assert_eq!(max.bit_len(), 576);
        assert!(Rank::from_u64(2) > Rank::from_u64(1));
    }
}
