//! Offline public verification (C2-EXP-1 §6) and the public intermediates used for
//! cross-language comparison. No secret data is read or produced.
use crate::Reject;
use crate::big::Rank;
use crate::codec::{Codec, Digits};
use crate::frame::{Context, frame, mstar};
use crate::hash::{Role, f, h};
use crate::witness::parse;

/// Chain endpoint index.
pub const TOP: usize = 1023;

/// Public values recomputed from (context, witness).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Intermediates {
    pub frame: Vec<u8>,
    pub mstar: Vec<u8>,
    pub digits: Digits,
    pub top: [u8; 36],
    pub leaf: [u8; 33],
    pub root: [u8; 33],
    pub program: [u8; 40],
}

/// unrank(H_20(u64|M*| || M*)) with a big-endian rank (CONV-3).
pub fn digits_of(codec: &Codec, mstar: &[u8]) -> Result<Digits, Reject> {
    let mut a = Vec::with_capacity(8 + mstar.len());
    a.extend_from_slice(&(mstar.len() as u64).to_be_bytes());
    a.extend_from_slice(mstar);
    codec.unrank(&Rank::from_be_bytes(&h(Role::Rank, &a))?)
}

fn step(id: &[u8; 32], j: u8, t: u16, x: &[u8; 36]) -> [u8; 36] {
    let mut a = [0u8; 71];
    a[..32].copy_from_slice(id);
    a[32] = j;
    a[33..35].copy_from_slice(&t.to_be_bytes());
    a[35..].copy_from_slice(x);
    f::<36>(Role::Chain, &a)
}

/// X[j,to] from X[j,from].
pub fn walk(id: &[u8; 32], j: u8, from: u16, to: u16, mut x: [u8; 36]) -> [u8; 36] {
    for t in from..to {
        x = step(id, j, t, &x);
    }
    x
}

/// K = F_22(I || endpoints).
pub fn top(id: &[u8; 32], ends: &[[u8; 36]; 53]) -> [u8; 36] {
    let mut a = Vec::with_capacity(32 + 53 * 36);
    a.extend_from_slice(id);
    for e in ends {
        a.extend_from_slice(e);
    }
    f::<36>(Role::Top, &a)
}

/// F_05(salt || 00 || u32 v || I || K).
pub fn leaf(salt: &[u8; 64], v: u32, id: &[u8; 32], k: &[u8; 36]) -> [u8; 33] {
    let mut a = Vec::with_capacity(137);
    a.extend_from_slice(salt);
    a.push(0);
    a.extend_from_slice(&v.to_be_bytes());
    a.extend_from_slice(id);
    a.extend_from_slice(k);
    f::<33>(Role::Leaf, &a)
}

fn parent(salt: &[u8; 64], height: u8, p: u32, l: &[u8; 33], r: &[u8; 33]) -> [u8; 33] {
    let mut a = Vec::with_capacity(135);
    a.extend_from_slice(salt);
    a.push(height);
    a.extend_from_slice(&p.to_be_bytes());
    a.extend_from_slice(l);
    a.extend_from_slice(r);
    f::<33>(Role::Node, &a)
}

/// Folds 32 siblings; the current node is the right child iff bit h-1 of v is 1.
pub fn fold(salt: &[u8; 64], v: u32, mut cur: [u8; 33], sib: &[[u8; 33]; 32]) -> [u8; 33] {
    for (height, s) in (1u8..=32).zip(sib.iter()) {
        let v64 = u64::from(v);
        let p = (v64 >> height) as u32;
        cur = if (v64 >> (height - 1)) & 1 == 1 {
            parent(salt, height, p, s, &cur)
        } else {
            parent(salt, height, p, &cur, s)
        };
    }
    cur
}

/// First 40 bytes of H_08(salt || root).
pub fn program(salt: &[u8; 64], root: &[u8; 33]) -> [u8; 40] {
    let mut a = Vec::with_capacity(97);
    a.extend_from_slice(salt);
    a.extend_from_slice(root);
    f::<40>(Role::Program, &a)
}

fn spent_script(c: &Context) -> Result<&[u8], Reject> {
    let coin = c
        .coins
        .get(c.index as usize)
        .ok_or(Reject::Context("index"))?;
    let s = coin.script.as_slice();
    if s.len() != 42 || s[..2] != [0x53, 0x28] {
        return Err(Reject::SpentTemplate);
    }
    Ok(s)
}

/// Recomputes every public intermediate. Does not decide acceptance.
pub fn intermediates(codec: &Codec, c: &Context, w: &[u8]) -> Result<Intermediates, Reject> {
    let o = parse(w)?;
    spent_script(c)?;
    let fr = frame(c)?;
    let ms = mstar(&fr, &o);
    let digits = digits_of(codec, &ms)?;
    let mut ends = [[0u8; 36]; 53];
    for (j, ((e, tok), x)) in ends
        .iter_mut()
        .zip(o.tokens.iter())
        .zip(digits.iter())
        .enumerate()
    {
        *e = walk(&o.id, j as u8, *x, TOP as u16, *tok);
    }
    let k = top(&o.id, &ends);
    let lf = leaf(&o.salt, o.pos, &o.id, &k);
    let root = fold(&o.salt, o.pos, lf, &o.siblings);
    let program = program(&o.salt, &root);
    Ok(Intermediates {
        frame: fr,
        mstar: ms,
        digits,
        top: k,
        leaf: lf,
        root,
        program,
    })
}

/// Accepts iff the recomputed program equals spent-script bytes 2..42. Any failure rejects.
pub fn verify(codec: &Codec, c: &Context, w: &[u8]) -> Result<(), Reject> {
    let i = intermediates(codec, c, w)?;
    if spent_script(c)?[2..] != i.program[..] {
        return Err(Reject::ProgramMismatch);
    }
    Ok(())
}
