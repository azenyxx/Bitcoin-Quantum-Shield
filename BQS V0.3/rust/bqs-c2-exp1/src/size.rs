//! Reference transaction accounting for one c2 input (C2-EXP-1 §7). Fixture accounting only;
//! not a general worst-case or policy qualification.
use crate::Reject;
use crate::witness::WITNESS_LEN;

/// Transaction bytes, weight units and virtual bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sizes {
    pub tx: u64,
    pub wu: u64,
    pub vb: u64,
}

/// Single-input transaction with `stripped` bytes: tx = s+2+3,069; WU = 4s+2+3,069; vB = ceil(WU/4).
pub fn single_input(stripped: u64) -> Result<Sizes, Reject> {
    let extra = 2 + WITNESS_LEN as u64;
    let tx = stripped.checked_add(extra).ok_or(Reject::Overflow)?;
    let wu = stripped
        .checked_mul(4)
        .and_then(|v| v.checked_add(extra))
        .ok_or(Reject::Overflow)?;
    Ok(Sizes {
        tx,
        wu,
        vb: wu.div_ceil(4),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_fixture() {
        assert_eq!(
            single_input(102).unwrap(),
            Sizes {
                tx: 3173,
                wu: 3479,
                vb: 870
            }
        );
        assert_eq!(single_input(u64::MAX), Err(Reject::Overflow));
    }
}
