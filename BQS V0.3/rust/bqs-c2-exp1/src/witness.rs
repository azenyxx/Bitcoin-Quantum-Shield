//! Serialized witness (3,069 B) = stack count 0x01 + CompactSize `fd f9 0b` + item (3,065 B).
//! Layout per C2-EXP-1 §5. Parsing is structural only; it does not verify anything.
use crate::Reject;

/// Profile identifier (CONV-1, experimental).
pub const PROFILE: u8 = 0xC2;
/// Item length.
pub const ITEM_LEN: usize = 1 + 32 + 64 + 4 + 53 * 36 + 32 * 33;
/// Serialized witness length.
pub const WITNESS_LEN: usize = 4 + ITEM_LEN;
const _: () = assert!(ITEM_LEN == 3065 && WITNESS_LEN == 3069);
const PREFIX: [u8; 4] = [0x01, 0xfd, (ITEM_LEN & 0xff) as u8, (ITEM_LEN >> 8) as u8];

/// Public fields of one opening.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    pub id: [u8; 32],
    pub salt: [u8; 64],
    pub pos: u32,
    pub tokens: [[u8; 36]; 53],
    pub siblings: [[u8; 33]; 32],
}

struct Cursor<'a> {
    b: &'a [u8],
}

impl Cursor<'_> {
    fn take<const L: usize>(&mut self) -> Result<[u8; L], Reject> {
        let (head, tail) = self.b.split_at_checked(L).ok_or(Reject::WitnessLength(0))?;
        self.b = tail;
        head.try_into().map_err(|_| Reject::WitnessLength(0))
    }
}

/// Parses a serialized witness. Rejects any length, framing or profile deviation.
pub fn parse(w: &[u8]) -> Result<Opening, Reject> {
    if w.len() != WITNESS_LEN {
        return Err(Reject::WitnessLength(w.len()));
    }
    if w[..4] != PREFIX {
        return Err(Reject::StackFraming);
    }
    if w[4] != PROFILE {
        return Err(Reject::Profile(w[4]));
    }
    let mut c = Cursor { b: &w[5..] };
    let mut o = Opening {
        id: c.take()?,
        salt: c.take()?,
        pos: u32::from_be_bytes(c.take()?),
        tokens: [[0; 36]; 53],
        siblings: [[0; 33]; 32],
    };
    for t in o.tokens.iter_mut() {
        *t = c.take()?;
    }
    for s in o.siblings.iter_mut() {
        *s = c.take()?;
    }
    if !c.b.is_empty() {
        return Err(Reject::WitnessLength(w.len()));
    }
    Ok(o)
}

/// Serializes an opening into exactly 3,069 bytes.
pub fn serialize(o: &Opening) -> [u8; WITNESS_LEN] {
    let mut v = Vec::with_capacity(WITNESS_LEN);
    v.extend_from_slice(&PREFIX);
    v.push(PROFILE);
    v.extend_from_slice(&o.id);
    v.extend_from_slice(&o.salt);
    v.extend_from_slice(&o.pos.to_be_bytes());
    for t in &o.tokens {
        v.extend_from_slice(t);
    }
    for s in &o.siblings {
        v.extend_from_slice(s);
    }
    let mut out = [0u8; WITNESS_LEN];
    out.copy_from_slice(&v);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Opening {
        let mut o = Opening {
            id: [1; 32],
            salt: [2; 64],
            pos: 0x0102_0304,
            tokens: [[3; 36]; 53],
            siblings: [[4; 33]; 32],
        };
        o.tokens[52][35] = 9;
        o.siblings[0][0] = 7;
        o
    }

    #[test]
    fn layout_and_round_trip() {
        let w = serialize(&sample());
        assert_eq!(&w[..5], &[0x01, 0xfd, 0xf9, 0x0b, 0xc2]);
        assert_eq!(&w[101..105], &[1, 2, 3, 4]);
        assert_eq!(w[2012], 9);
        assert_eq!(w[2013], 7);
        assert_eq!(parse(&w).unwrap(), sample());
    }

    #[test]
    fn structural_rejections() {
        let w = serialize(&sample());
        assert_eq!(parse(&w[..3068]), Err(Reject::WitnessLength(3068)));
        let mut e = w.to_vec();
        e.push(0);
        assert_eq!(parse(&e), Err(Reject::WitnessLength(3070)));
        for i in 0..4 {
            let mut m = w;
            m[i] ^= 1;
            assert_eq!(parse(&m), Err(Reject::StackFraming));
        }
        let mut m = w;
        m[4] = 0xc1;
        assert_eq!(parse(&m), Err(Reject::Profile(0xc1)));
    }
}
