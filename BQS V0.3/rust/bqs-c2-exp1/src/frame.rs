//! Public context validation and frame M per PF-EXP §2 (C2-EXP-1 §4, §6 step 1).
use crate::Reject;
use crate::witness::{Opening, PROFILE};

/// 21,000,000 BTC in satoshi.
pub const MAX_MONEY: u64 = 2_100_000_000_000_000;

/// One spent coin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coin {
    pub amount: u64,
    pub script: Vec<u8>,
}

/// Node-validated context; a wallet-supplied digest is never accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Context {
    pub genesis: [u8; 32],
    pub stripped: Vec<u8>,
    pub index: u32,
    pub coins: Vec<Coin>,
}

struct Reader<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: u64) -> Result<&'a [u8], Reject> {
        let n = usize::try_from(n).map_err(|_| Reject::Context("truncated"))?;
        let end = self
            .p
            .checked_add(n)
            .filter(|e| *e <= self.b.len())
            .ok_or(Reject::Context("truncated"))?;
        let s = &self.b[self.p..end];
        self.p = end;
        Ok(s)
    }

    fn le(&mut self, n: u64) -> Result<u64, Reject> {
        Ok(self
            .take(n)?
            .iter()
            .rev()
            .fold(0u64, |v, b| (v << 8) | u64::from(*b)))
    }

    fn compact(&mut self) -> Result<u64, Reject> {
        let first = self.take(1)?[0];
        let (n, min) = match first {
            0..=252 => return Ok(u64::from(first)),
            253 => (2, 253),
            254 => (4, 0x1_0000),
            255 => (8, 0x1_0000_0000),
        };
        let v = self.le(n)?;
        if v < min {
            return Err(Reject::Context("noncanonical CompactSize"));
        }
        Ok(v)
    }
}

/// M = "BQSFTX" || G || 0xC2 || u64|T| || T || u32 i || u32 n || per coin (LE64 amount || u64|script| || script).
pub fn frame(c: &Context) -> Result<Vec<u8>, Reject> {
    let t = &c.stripped;
    let tlen = t.len() as u64;
    let mut r = Reader { b: t, p: 0 };
    r.take(4)?;
    let n = r.compact()?;
    if n == 0 || n > tlen {
        return Err(Reject::Context("input count"));
    }
    let mut outpoints: Vec<&[u8]> = Vec::new();
    let mut selected_sig = None;
    for i in 0..n {
        outpoints.push(r.take(36)?);
        let l = r.compact()?;
        r.take(l)?;
        r.take(4)?;
        if i == u64::from(c.index) {
            selected_sig = Some(l);
        }
    }
    let m = r.compact()?;
    if m > tlen {
        return Err(Reject::Context("output count"));
    }
    for _ in 0..m {
        if r.le(8)? > MAX_MONEY {
            return Err(Reject::Context("output amount"));
        }
        let l = r.compact()?;
        r.take(l)?;
    }
    r.take(4)?;
    if r.p != t.len() {
        return Err(Reject::Context("trailing bytes"));
    }
    if u64::from(c.index) >= n || c.coins.len() as u64 != n {
        return Err(Reject::Context("coins"));
    }
    if selected_sig != Some(0) {
        return Err(Reject::Context("selected scriptSig not empty"));
    }
    let mut sorted = outpoints.clone();
    sorted.sort_unstable();
    if sorted.windows(2).any(|w| w[0] == w[1]) {
        return Err(Reject::Context("duplicate outpoint"));
    }
    let count = u32::try_from(n).map_err(|_| Reject::Context("input count"))?;
    let mut out = Vec::with_capacity(55 + t.len());
    out.extend_from_slice(b"BQSFTX");
    out.extend_from_slice(&c.genesis);
    out.push(PROFILE);
    out.extend_from_slice(&tlen.to_be_bytes());
    out.extend_from_slice(t);
    out.extend_from_slice(&c.index.to_be_bytes());
    out.extend_from_slice(&count.to_be_bytes());
    for coin in &c.coins {
        if coin.amount > MAX_MONEY {
            return Err(Reject::Context("spent amount"));
        }
        out.extend_from_slice(&coin.amount.to_le_bytes());
        out.extend_from_slice(&(coin.script.len() as u64).to_be_bytes());
        out.extend_from_slice(&coin.script);
    }
    Ok(out)
}

/// M* = M || I || salt || u32 pos.
pub fn mstar(frame: &[u8], o: &Opening) -> Vec<u8> {
    let mut out = Vec::with_capacity(frame.len() + 100);
    out.extend_from_slice(frame);
    out.extend_from_slice(&o.id);
    out.extend_from_slice(&o.salt);
    out.extend_from_slice(&o.pos.to_be_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tx(count: &[u8], sig: u8, trailing: bool) -> Vec<u8> {
        let mut t = vec![2, 0, 0, 0];
        t.extend_from_slice(count);
        t.extend_from_slice(&[7u8; 36]);
        t.push(sig);
        t.extend(std::iter::repeat_n(0x51, usize::from(sig)));
        t.extend_from_slice(&[0xff; 4]);
        t.extend_from_slice(&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        t.extend_from_slice(&[0; 4]);
        if trailing {
            t.push(0);
        }
        t
    }

    fn ctx(t: Vec<u8>) -> Context {
        Context {
            genesis: [9; 32],
            stripped: t,
            index: 0,
            coins: vec![Coin {
                amount: 5,
                script: vec![0x53],
            }],
        }
    }

    #[test]
    fn frame_layout_and_rejections() {
        let t = tx(&[1], 0, false);
        let m = frame(&ctx(t.clone())).unwrap();
        assert_eq!(m.len(), 55 + t.len() + 16 + 1);
        assert_eq!(&m[..6], b"BQSFTX");
        assert_eq!(m[38], 0xC2);
        assert_eq!(
            frame(&ctx(tx(&[0xfd, 1, 0], 0, false))),
            Err(Reject::Context("noncanonical CompactSize"))
        );
        assert_eq!(
            frame(&ctx(tx(&[1], 1, false))),
            Err(Reject::Context("selected scriptSig not empty"))
        );
        assert_eq!(
            frame(&ctx(tx(&[1], 0, true))),
            Err(Reject::Context("trailing bytes"))
        );
        let mut c = ctx(t);
        c.coins[0].amount = MAX_MONEY + 1;
        assert_eq!(frame(&c), Err(Reject::Context("spent amount")));
    }
}
