//! BQS CP5 — BQS Native experimental authorization (ISOLATED HARNESS ONLY, NON-PRODUCTION).
//! Output: OP_3 <32-byte Merkle root> ("BQS-P2MR-X", key-path-free; experimental witness version 3 — on real
//! nodes this is an unknown witness version and would be ANYONE-CAN-SPEND: never fund such outputs).
use bqs_pqcrypto::{self as pq, AlgId, PqError};
use sha2::{Digest, Sha256, Sha512};

pub const OP_3: u8 = 0x53;
pub const LEAF_VERSION_PQ: u8 = 0xb0;
/// Harness-only opcode byte. On real tapscript nodes 0xbb is OP_SUCCESS187 — another reason this is harness-only.
pub const OP_CHECKPQSIG_X: u8 = 0xbb;
pub const AUTHMSG_MAGIC: &[u8] = b"BQSAM";
pub const AUTHMSG_VERSION: u8 = 1;
pub const DOMAIN: &[u8] = b"bqs-native-x/synthetic-regtest";
pub const BIND_ALL: u8 = 0x00;
pub const MAX_TX_BYTES: usize = 4_000_000;
/// CP8A instrumentation: statistics only, never consulted for any authorization decision.
pub mod counters {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    pub static PARSE: AtomicU64 = AtomicU64::new(0);
    pub static PARSE_BYTES: AtomicU64 = AtomicU64::new(0);
    pub static SER: AtomicU64 = AtomicU64::new(0);
    pub static CTXHASH: AtomicU64 = AtomicU64::new(0);
    pub static SIGV: AtomicU64 = AtomicU64::new(0);
    pub static CTX_CREATE: AtomicU64 = AtomicU64::new(0);
    pub static CTX_DESTROY: AtomicU64 = AtomicU64::new(0);
    pub static SPENT_PARSE: AtomicU64 = AtomicU64::new(0);
    pub const NAMES: [&str; 8] = ["tx_parse", "tx_parse_bytes", "tx_serialize", "txctx_hash_320", "sig_verify", "ctx_create", "ctx_destroy", "spent_parse"];
    fn all() -> [&'static AtomicU64; 8] { [&PARSE, &PARSE_BYTES, &SER, &CTXHASH, &SIGV, &CTX_CREATE, &CTX_DESTROY, &SPENT_PARSE] }
    pub fn snapshot() -> [u64; 8] { let a = all(); let mut o = [0u64; 8]; for i in 0..8 { o[i] = a[i].load(Relaxed); } o }
    pub fn reset() { for c in all() { c.store(0, Relaxed); } }
    pub fn inc(c: &AtomicU64, n: u64) { c.fetch_add(n, Relaxed); }
}
pub mod ctx;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TxIn { pub prev_txid: [u8; 32], pub prev_vout: u32, pub script_sig: Vec<u8>, pub sequence: u32, pub witness: Vec<Vec<u8>> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TxOut { pub value: u64, pub script: Vec<u8> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tx { pub version: i32, pub inputs: Vec<TxIn>, pub outputs: Vec<TxOut>, pub locktime: u32 }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeError {
    Parse(&'static str), ExperimentalDisabled, NotNativeOutput, InputIndex, SpentOutputsMismatch, ScriptSigNotEmpty,
    WitnessItemCount(usize), WitnessTooLarge(usize), ControlBlockMalformed, UnknownLeafVersion(u8), PathTooDeep(usize),
    CommitmentMismatch, LeafTemplateInvalid, Crypto(PqError),
    /// CP6 additions
    ProfileAlgorithmForbidden(u8), ProgramLength(usize),
}

#[derive(Clone, Debug)]
pub struct ExpConfig { pub enabled: bool, pub max_witness_bytes: usize, pub max_depth: usize }
impl Default for ExpConfig {
    /// Experimental mode is DISABLED by default.
    fn default() -> Self { Self { enabled: false, max_witness_bytes: 33_000, max_depth: 32 } }
}

pub fn compact(out: &mut Vec<u8>, n: u64) {
    if n < 0xfd { out.push(n as u8) } else if n <= 0xffff { out.push(0xfd); out.extend_from_slice(&(n as u16).to_le_bytes()) }
    else if n <= 0xffff_ffff { out.push(0xfe); out.extend_from_slice(&(n as u32).to_le_bytes()) } else { out.push(0xff); out.extend_from_slice(&n.to_le_bytes()) }
}
struct Rd<'a> { b: &'a [u8], i: usize }
impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], NativeError> {
        if n > self.b.len() - self.i { return Err(NativeError::Parse("truncated")); }
        let s = &self.b[self.i..self.i + n]; self.i += n; Ok(s)
    }
    fn u32(&mut self) -> Result<u32, NativeError> { let mut a = [0u8; 4]; a.copy_from_slice(self.take(4)?); Ok(u32::from_le_bytes(a)) }
    fn u64(&mut self) -> Result<u64, NativeError> { let mut a = [0u8; 8]; a.copy_from_slice(self.take(8)?); Ok(u64::from_le_bytes(a)) }
    /// CP6 (F-41): canonical CompactSize only (Core ReadCompactSize semantics); size limit enforced in count().
    fn compact(&mut self) -> Result<u64, NativeError> {
        let f = self.take(1)?[0];
        let v = match f { 0xfd => { let mut a = [0u8; 2]; a.copy_from_slice(self.take(2)?); u16::from_le_bytes(a) as u64 }, 0xfe => self.u32()? as u64, 0xff => self.u64()?, x => x as u64 };
        let canonical = match f { 0xfd => v >= 0xfd, 0xfe => v > 0xffff, 0xff => v > 0xffff_ffff, _ => true };
        if !canonical { return Err(NativeError::Parse("non-canonical compactsize")); }
        Ok(v)
    }
    /// Bounded count: never allocates more items than the remaining bytes could encode.
    fn count(&mut self, min_item: u64) -> Result<usize, NativeError> {
        let n = self.compact()?; let rem = (self.b.len() - self.i) as u64;
        if n > rem / min_item.max(1) { return Err(NativeError::Parse("count exceeds remaining bytes")); }
        if n > 0x0200_0000 { return Err(NativeError::Parse("compactsize too large")); }
        Ok(n as usize)
    }
    fn bytes(&mut self) -> Result<Vec<u8>, NativeError> { let n = self.count(1)?; Ok(self.take(n)?.to_vec()) }
}
pub fn parse_tx(b: &[u8]) -> Result<Tx, NativeError> {
    counters::inc(&counters::PARSE, 1); counters::inc(&counters::PARSE_BYTES, b.len() as u64);
    if b.len() > MAX_TX_BYTES { return Err(NativeError::Parse("tx too large")); }
    let mut r = Rd { b, i: 0 };
    let version = r.u32()? as i32;
    let mut seg = false;
    if b.len() > r.i + 1 && b[r.i] == 0 {
        if b[r.i + 1] == 1 { seg = true; r.i += 2; } else { return Err(NativeError::Parse("unknown optional data or empty vin")); }
    }
    let nin = r.count(41)?; let mut inputs = Vec::with_capacity(nin);
    for _ in 0..nin {
        let mut t = [0u8; 32]; t.copy_from_slice(r.take(32)?);
        let v = r.u32()?; let ss = r.bytes()?; let sq = r.u32()?;
        inputs.push(TxIn { prev_txid: t, prev_vout: v, script_sig: ss, sequence: sq, witness: vec![] });
    }
    let nout = r.count(9)?; let mut outputs = Vec::with_capacity(nout);
    for _ in 0..nout { let v = r.u64()?; let s = r.bytes()?; outputs.push(TxOut { value: v, script: s }); }
    if seg { for inp in inputs.iter_mut() { let k = r.count(1)?; let mut w = Vec::with_capacity(k); for _ in 0..k { w.push(r.bytes()?); } inp.witness = w; } }
    if seg && inputs.iter().all(|i| i.witness.is_empty()) { return Err(NativeError::Parse("superfluous witness record")); }
    let locktime = r.u32()?;
    if r.i != b.len() { return Err(NativeError::Parse("trailing bytes")); }
    Ok(Tx { version, inputs, outputs, locktime })
}
pub fn serialize_tx(tx: &Tx, with_witness: bool) -> Vec<u8> {
    counters::inc(&counters::SER, 1);
    let wit = with_witness && tx.inputs.iter().any(|i| !i.witness.is_empty());
    let mut o = Vec::new(); o.extend_from_slice(&tx.version.to_le_bytes());
    if wit { o.extend_from_slice(&[0, 1]); }
    compact(&mut o, tx.inputs.len() as u64);
    for i in &tx.inputs { o.extend_from_slice(&i.prev_txid); o.extend_from_slice(&i.prev_vout.to_le_bytes()); compact(&mut o, i.script_sig.len() as u64); o.extend_from_slice(&i.script_sig); o.extend_from_slice(&i.sequence.to_le_bytes()); }
    compact(&mut o, tx.outputs.len() as u64);
    for t in &tx.outputs { o.extend_from_slice(&t.value.to_le_bytes()); compact(&mut o, t.script.len() as u64); o.extend_from_slice(&t.script); }
    if wit { for i in &tx.inputs { compact(&mut o, i.witness.len() as u64); for w in &i.witness { compact(&mut o, w.len() as u64); o.extend_from_slice(w); } } }
    o.extend_from_slice(&tx.locktime.to_le_bytes()); o
}
/// (base bytes, total bytes, weight, vsize) per BIP-141 accounting.
pub fn weight(tx: &Tx) -> (usize, usize, usize, usize) {
    let b = serialize_tx(tx, false).len(); let t = serialize_tx(tx, true).len(); let w = 3 * b + t; (b, t, w, (w + 3) / 4)
}
pub fn tagged(tag: &[u8], data: &[u8]) -> [u8; 32] {
    let t = Sha256::digest(tag); let mut h = Sha256::new(); h.update(&t); h.update(&t); h.update(data);
    let mut o = [0u8; 32]; o.copy_from_slice(&h.finalize()); o
}
pub fn leaf_hash(ver: u8, script: &[u8]) -> [u8; 32] {
    let mut d = vec![ver]; compact(&mut d, script.len() as u64); d.extend_from_slice(script); tagged(b"BQS/P2MR-X/leaf", &d)
}
pub fn branch(a: &[u8; 32], b: &[u8; 32]) -> [u8; 32] {
    let mut d = Vec::with_capacity(64);
    if a <= b { d.extend_from_slice(a); d.extend_from_slice(b) } else { d.extend_from_slice(b); d.extend_from_slice(a) }
    tagged(b"BQS/P2MR-X/branch", &d)
}
/// Merkle root and per-leaf paths (adjacent pairing, odd node carried up).
pub fn merkle(leaves: &[[u8; 32]]) -> ([u8; 32], Vec<Vec<[u8; 32]>>) {
    let mut paths = vec![Vec::new(); leaves.len()];
    let mut level: Vec<([u8; 32], Vec<usize>)> = leaves.iter().enumerate().map(|(i, h)| (*h, vec![i])).collect();
    while level.len() > 1 {
        let mut next = Vec::new(); let mut i = 0;
        while i < level.len() {
            if i + 1 < level.len() {
                let (a, ia) = level[i].clone(); let (b, ib) = level[i + 1].clone();
                for &k in &ia { paths[k].push(b); } for &k in &ib { paths[k].push(a); }
                let mut m = ia; m.extend(ib); next.push((branch(&a, &b), m)); i += 2;
            } else { next.push(level[i].clone()); i += 1; }
        }
        level = next;
    }
    (level[0].0, paths)
}
pub fn native_spk(root: &[u8; 32]) -> Vec<u8> { let mut s = vec![OP_3, 0x20]; s.extend_from_slice(root); s }
pub fn is_native_spk(s: &[u8]) -> bool { s.len() == 34 && s[0] == OP_3 && s[1] == 0x20 }
pub fn control_block(ver: u8, path: &[[u8; 32]]) -> Vec<u8> { let mut c = vec![ver]; for p in path { c.extend_from_slice(p); } c }
/// Strict leaf template: 0x01 <alg> <pk_len> <pk> OP_CHECKPQSIG_X. Nothing else is accepted.
pub fn leaf_script(alg: AlgId, pk: &[u8]) -> Vec<u8> { let mut s = vec![0x01, alg.to_byte(), pk.len() as u8]; s.extend_from_slice(pk); s.push(OP_CHECKPQSIG_X); s }
pub fn parse_leaf(s: &[u8]) -> Result<(AlgId, &[u8]), NativeError> {
    if s.len() < 4 || s[0] != 0x01 { return Err(NativeError::LeafTemplateInvalid); }
    let alg = AlgId::from_byte(s[1]).map_err(NativeError::Crypto)?;
    let pl = alg.pk_len();
    if s[2] as usize != pl || s.len() != 3 + pl + 1 || s[s.len() - 1] != OP_CHECKPQSIG_X { return Err(NativeError::LeafTemplateInvalid); }
    Ok((alg, &s[3..3 + pl]))
}
/// Canonical authorization message BQSAM v1 (length-prefixed, witness-free => no circularity).
pub fn auth_message(tx: &Tx, spent: &[TxOut], idx: usize, leaf: &[u8; 32], alg: AlgId) -> Result<Vec<u8>, NativeError> {
    if spent.len() != tx.inputs.len() { return Err(NativeError::SpentOutputsMismatch); }
    if idx >= tx.inputs.len() { return Err(NativeError::InputIndex); }
    let mut m = Vec::new();
    m.extend_from_slice(AUTHMSG_MAGIC); m.push(AUTHMSG_VERSION); m.push(DOMAIN.len() as u8); m.extend_from_slice(DOMAIN);
    m.push(alg.to_byte()); m.push(BIND_ALL);
    m.extend_from_slice(&tx.version.to_le_bytes()); m.extend_from_slice(&tx.locktime.to_le_bytes());
    m.extend_from_slice(&(tx.inputs.len() as u32).to_le_bytes());
    for (i, s) in tx.inputs.iter().zip(spent) {
        m.extend_from_slice(&i.prev_txid); m.extend_from_slice(&i.prev_vout.to_le_bytes()); m.extend_from_slice(&s.value.to_le_bytes());
        m.extend_from_slice(&(s.script.len() as u32).to_le_bytes()); m.extend_from_slice(&s.script); m.extend_from_slice(&i.sequence.to_le_bytes());
    }
    m.extend_from_slice(&(tx.outputs.len() as u32).to_le_bytes());
    for o in &tx.outputs { m.extend_from_slice(&o.value.to_le_bytes()); m.extend_from_slice(&(o.script.len() as u32).to_le_bytes()); m.extend_from_slice(&o.script); }
    m.extend_from_slice(&(idx as u32).to_le_bytes()); m.extend_from_slice(leaf); Ok(m)
}
pub fn sign_input(alg: AlgId, sk: &[u8], tx: &Tx, spent: &[TxOut], idx: usize, leaf: &[u8]) -> Result<Vec<u8>, NativeError> {
    let lh = leaf_hash(LEAF_VERSION_PQ, leaf); let msg = auth_message(tx, spent, idx, &lh, alg)?;
    pq::sign(alg, sk, &msg, pq::BQS_FIPS205_CONTEXT, None).map_err(NativeError::Crypto)
}
/// Experimental consensus rule for one input spending a BQS-P2MR-X output. Fail-closed at every step.
pub fn verify_input(cfg: &ExpConfig, tx: &Tx, spent: &[TxOut], idx: usize) -> Result<(), NativeError> {
    if spent.len() != tx.inputs.len() { return Err(NativeError::SpentOutputsMismatch); }
    if idx >= tx.inputs.len() { return Err(NativeError::InputIndex); }
    let spk = &spent[idx].script;
    if !is_native_spk(spk) { return Err(NativeError::NotNativeOutput); }
    if !cfg.enabled { return Err(NativeError::ExperimentalDisabled); }
    let inp = &tx.inputs[idx];
    if !inp.script_sig.is_empty() { return Err(NativeError::ScriptSigNotEmpty); }
    let total: usize = inp.witness.iter().map(|x| x.len()).sum();
    if total > cfg.max_witness_bytes { return Err(NativeError::WitnessTooLarge(total)); }
    if inp.witness.len() != 3 { return Err(NativeError::WitnessItemCount(inp.witness.len())); }
    let (sig, leaf, ctrl) = (&inp.witness[0], &inp.witness[1], &inp.witness[2]);
    if ctrl.is_empty() || (ctrl.len() - 1) % 32 != 0 { return Err(NativeError::ControlBlockMalformed); }
    if ctrl[0] != LEAF_VERSION_PQ { return Err(NativeError::UnknownLeafVersion(ctrl[0])); }
    let depth = (ctrl.len() - 1) / 32;
    if depth > cfg.max_depth { return Err(NativeError::PathTooDeep(depth)); }
    let lh = leaf_hash(ctrl[0], leaf); let mut cur = lh;
    for c in ctrl[1..].chunks(32) { let mut h = [0u8; 32]; h.copy_from_slice(c); cur = branch(&cur, &h); }
    if cur[..] != spk[2..] { return Err(NativeError::CommitmentMismatch); }
    let (alg, pk) = parse_leaf(leaf)?;
    if sig.len() != alg.sig_len() { return Err(NativeError::Crypto(PqError::BadLength { what: "signature", expected: alg.sig_len(), got: sig.len() })); }
    let msg = auth_message(tx, spent, idx, &lh, alg)?;
    { counters::inc(&counters::SIGV, 1); pq::verify(alg, pk, &msg, pq::BQS_FIPS205_CONTEXT, sig) }.map_err(NativeError::Crypto)
}

// ============================ CP6 additions ============================
pub const OP_PUSH40: u8 = 0x28;
pub const LEAF_VERSION_320: u8 = 0xb3;
pub const CTX_320: &[u8] = b"BQS-NATIVE-X/320-HIGH/v1";
pub const DOMAIN_320: &[u8] = b"bqs-native-x/320-high";
pub const AUTHMSG_VERSION_320: u8 = 2;
pub const MAX_DEPTH_320: usize = 32;
pub const MAX_WITNESS_320: usize = 33_000;

/// H320(tag, data) = first 40 bytes of SHA-512( u8(len(tag)) || tag || data ). Prefix-free domain separation.
pub fn h320(tag: &[u8], data: &[u8]) -> [u8; 40] {
    let mut h = Sha512::new(); h.update([tag.len() as u8]); h.update(tag); h.update(data);
    let d = h.finalize(); let mut o = [0u8; 40]; o.copy_from_slice(&d[..40]); o
}
pub fn leaf_hash_320(ver: u8, script: &[u8]) -> [u8; 40] { let mut d = vec![ver]; compact(&mut d, script.len() as u64); d.extend_from_slice(script); h320(b"BQS-320/leaf/v1", &d) }
/// Canonical ordering: lexicographically smaller child first.
pub fn branch_320(a: &[u8; 40], b: &[u8; 40]) -> [u8; 40] {
    let mut d = Vec::with_capacity(80);
    if a <= b { d.extend_from_slice(a); d.extend_from_slice(b) } else { d.extend_from_slice(b); d.extend_from_slice(a) }
    h320(b"BQS-320/branch/v1", &d)
}
pub fn merkle_320(leaves: &[[u8; 40]]) -> ([u8; 40], Vec<Vec<[u8; 40]>>) {
    let mut paths = vec![Vec::new(); leaves.len()];
    let mut level: Vec<([u8; 40], Vec<usize>)> = leaves.iter().enumerate().map(|(i, h)| (*h, vec![i])).collect();
    while level.len() > 1 {
        let mut next = Vec::new(); let mut i = 0;
        while i < level.len() {
            if i + 1 < level.len() {
                let (a, ia) = level[i].clone(); let (b, ib) = level[i + 1].clone();
                for &k in &ia { paths[k].push(b); } for &k in &ib { paths[k].push(a); }
                let mut m = ia; m.extend(ib); next.push((branch_320(&a, &b), m)); i += 2;
            } else { next.push(level[i].clone()); i += 1; }
        }
        level = next;
    }
    (level[0].0, paths)
}
pub fn native_spk_320(root: &[u8; 40]) -> Vec<u8> { let mut s = vec![OP_3, OP_PUSH40]; s.extend_from_slice(root); s }
pub fn control_block_320(ver: u8, path: &[[u8; 40]]) -> Vec<u8> { let mut c = vec![ver]; for p in path { c.extend_from_slice(p); } c }
fn txctx_ser(tx: &Tx, spent: &[TxOut]) -> Vec<u8> {
    let mut m = Vec::new();
    m.extend_from_slice(&tx.version.to_le_bytes()); m.extend_from_slice(&tx.locktime.to_le_bytes());
    m.extend_from_slice(&(tx.inputs.len() as u32).to_le_bytes());
    for (i, s) in tx.inputs.iter().zip(spent) {
        m.extend_from_slice(&i.prev_txid); m.extend_from_slice(&i.prev_vout.to_le_bytes()); m.extend_from_slice(&s.value.to_le_bytes());
        m.extend_from_slice(&(s.script.len() as u32).to_le_bytes()); m.extend_from_slice(&s.script); m.extend_from_slice(&i.sequence.to_le_bytes());
    }
    m.extend_from_slice(&(tx.outputs.len() as u32).to_le_bytes());
    for o in &tx.outputs { m.extend_from_slice(&o.value.to_le_bytes()); m.extend_from_slice(&(o.script.len() as u32).to_le_bytes()); m.extend_from_slice(&o.script); }
    m
}
/// Shared, cacheable transaction-context commitment (full 512-bit SHA-512, domain-separated).
pub fn txctx_hash_320(tx: &Tx, spent: &[TxOut]) -> Result<[u8; 64], NativeError> {
    counters::inc(&counters::CTXHASH, 1);
    if spent.len() != tx.inputs.len() { return Err(NativeError::SpentOutputsMismatch); }
    let tag: &[u8] = b"BQS-320/txctx/v1"; let mut h = Sha512::new(); h.update([tag.len() as u8]); h.update(tag); h.update(txctx_ser(tx, spent));
    let mut o = [0u8; 64]; o.copy_from_slice(&h.finalize()); Ok(o)
}
pub fn auth_message_320_with_ctx(ctx: &[u8; 64], idx: usize, leaf: &[u8; 40], alg: AlgId) -> Vec<u8> {
    let mut m = Vec::with_capacity(160);
    m.extend_from_slice(AUTHMSG_MAGIC); m.push(AUTHMSG_VERSION_320); m.push(DOMAIN_320.len() as u8); m.extend_from_slice(DOMAIN_320);
    m.push(alg.to_byte()); m.push(BIND_ALL); m.extend_from_slice(ctx); m.extend_from_slice(&(idx as u32).to_le_bytes()); m.extend_from_slice(leaf); m
}
/// BQSAM v2 (BQS-320-HIGH only). BQSAM v1 is unchanged and remains the BQS-256-REFERENCE message.
pub fn auth_message_320(tx: &Tx, spent: &[TxOut], idx: usize, leaf: &[u8; 40], alg: AlgId) -> Result<Vec<u8>, NativeError> {
    if idx >= tx.inputs.len() { return Err(NativeError::InputIndex); }
    let c = txctx_hash_320(tx, spent)?; Ok(auth_message_320_with_ctx(&c, idx, leaf, alg))
}
pub fn sign_input_320(sk: &[u8], tx: &Tx, spent: &[TxOut], idx: usize, leaf: &[u8]) -> Result<Vec<u8>, NativeError> {
    let lh = leaf_hash_320(LEAF_VERSION_320, leaf); let msg = auth_message_320(tx, spent, idx, &lh, AlgId::SlhDsaSha2_256s)?;
    pq::sign(AlgId::SlhDsaSha2_256s, sk, &msg, CTX_320, None).map_err(NativeError::Crypto)
}
/// BQS-320-HIGH spend rule: 40-byte program, 40-byte proof elements, leaf version 0xb3, SLH-DSA-SHA2-256s ONLY.
/// Historical (uncached) entry point: computes the BQSAM v2 transaction commitment for this call. Behaviour unchanged since CP6.
pub fn verify_input_320(cfg: &ExpConfig, tx: &Tx, spent: &[TxOut], idx: usize) -> Result<(), NativeError> { verify_input_320_core(cfg, tx, spent, idx, None) }
/// CP8A shared core. `ctxh` = precomputed txctx_hash_320(tx, spent) supplied by an immutable TxAuthContext that owns exactly `tx`/`spent`.
pub fn verify_input_320_core(cfg: &ExpConfig, tx: &Tx, spent: &[TxOut], idx: usize, ctxh: Option<&[u8; 64]>) -> Result<(), NativeError> {
    if spent.len() != tx.inputs.len() { return Err(NativeError::SpentOutputsMismatch); }
    if idx >= tx.inputs.len() { return Err(NativeError::InputIndex); }
    let spk = &spent[idx].script;
    if !(spk.len() == 42 && spk[0] == OP_3 && spk[1] == OP_PUSH40) { return Err(NativeError::NotNativeOutput); }
    if !cfg.enabled { return Err(NativeError::ExperimentalDisabled); }
    let inp = &tx.inputs[idx];
    if !inp.script_sig.is_empty() { return Err(NativeError::ScriptSigNotEmpty); }
    let total: usize = inp.witness.iter().map(|x| x.len()).sum();
    if total > MAX_WITNESS_320 { return Err(NativeError::WitnessTooLarge(total)); }
    if inp.witness.len() != 3 { return Err(NativeError::WitnessItemCount(inp.witness.len())); }
    let (sig, leaf, ctrl) = (&inp.witness[0], &inp.witness[1], &inp.witness[2]);
    if ctrl.is_empty() || (ctrl.len() - 1) % 40 != 0 { return Err(NativeError::ControlBlockMalformed); }
    if ctrl[0] != LEAF_VERSION_320 { return Err(NativeError::UnknownLeafVersion(ctrl[0])); }
    let depth = (ctrl.len() - 1) / 40;
    if depth > MAX_DEPTH_320 { return Err(NativeError::PathTooDeep(depth)); }
    let lh = leaf_hash_320(ctrl[0], leaf); let mut cur = lh;
    for c in ctrl[1..].chunks(40) { let mut h = [0u8; 40]; h.copy_from_slice(c); cur = branch_320(&cur, &h); }
    if cur[..] != spk[2..] { return Err(NativeError::CommitmentMismatch); }
    let (alg, pk) = parse_leaf(leaf)?;
    if alg != AlgId::SlhDsaSha2_256s { return Err(NativeError::ProfileAlgorithmForbidden(alg.to_byte())); }
    if sig.len() != alg.sig_len() { return Err(NativeError::Crypto(PqError::BadLength { what: "signature", expected: alg.sig_len(), got: sig.len() })); }
    let msg = match ctxh { Some(c) => auth_message_320_with_ctx(c, idx, &lh, alg), None => auth_message_320(tx, spent, idx, &lh, alg)? };
    { counters::inc(&counters::SIGV, 1); pq::verify(alg, pk, &msg, CTX_320, sig) }.map_err(NativeError::Crypto)
}
/// Profile dispatch: 32-byte program => BQS-256-REFERENCE (frozen CP5 rule), 40-byte => BQS-320-HIGH, other v3 sizes => reject.
pub fn verify_input_any(cfg: &ExpConfig, tx: &Tx, spent: &[TxOut], idx: usize) -> Result<(), NativeError> {
    if spent.len() != tx.inputs.len() { return Err(NativeError::SpentOutputsMismatch); }
    if idx >= tx.inputs.len() { return Err(NativeError::InputIndex); }
    let s = &spent[idx].script;
    if s.len() >= 2 && s[0] == OP_3 {
        match (s.len(), s[1]) { (34, 0x20) => verify_input(cfg, tx, spent, idx), (42, 0x28) => verify_input_320(cfg, tx, spent, idx), _ => Err(NativeError::ProgramLength(s.len() - 2)) }
    } else { Err(NativeError::NotNativeOutput) }
}
/// Transaction-level: every input whose prevout is an OP_3 program must authorize; other inputs are NOT checked here.
pub fn verify_tx(cfg: &ExpConfig, tx: &Tx, spent: &[TxOut]) -> Result<usize, (usize, NativeError)> {
    if spent.len() != tx.inputs.len() { return Err((0, NativeError::SpentOutputsMismatch)); }
    let mut n = 0;
    for i in 0..tx.inputs.len() { if spent[i].script.first() == Some(&OP_3) { verify_input_any(cfg, tx, spent, i).map_err(|e| (i, e))?; n += 1; } }
    Ok(n)
}
/// Stable error codes for the C ABI.
pub fn error_code(e: &NativeError) -> u32 {
    match e {
        NativeError::ExperimentalDisabled => 1, NativeError::NotNativeOutput => 2, NativeError::InputIndex => 3, NativeError::SpentOutputsMismatch => 4,
        NativeError::ScriptSigNotEmpty => 5, NativeError::WitnessItemCount(_) => 6, NativeError::WitnessTooLarge(_) => 7, NativeError::ControlBlockMalformed => 8,
        NativeError::UnknownLeafVersion(_) => 9, NativeError::PathTooDeep(_) => 10, NativeError::CommitmentMismatch => 11, NativeError::LeafTemplateInvalid => 12,
        NativeError::Crypto(PqError::UnknownAlgorithm(_)) => 13, NativeError::Crypto(PqError::BadLength { .. }) => 14,
        NativeError::Crypto(PqError::VerificationFailed) => 15, NativeError::Crypto(_) => 16, NativeError::ProfileAlgorithmForbidden(_) => 17,
        NativeError::Parse(_) => 18, NativeError::ProgramLength(_) => 19,
    }
}
/// Spent-output context encoding for the FFI: u32 count, then per output u64 value, u32 len, script.
pub fn serialize_spent(v: &[TxOut]) -> Vec<u8> {
    let mut o = Vec::new(); o.extend_from_slice(&(v.len() as u32).to_le_bytes());
    for t in v { o.extend_from_slice(&t.value.to_le_bytes()); o.extend_from_slice(&(t.script.len() as u32).to_le_bytes()); o.extend_from_slice(&t.script); }
    o
}
pub fn parse_spent(b: &[u8]) -> Result<Vec<TxOut>, NativeError> {
    counters::inc(&counters::SPENT_PARSE, 1);
    let mut r = Rd { b, i: 0 }; let n = r.u32()? as usize;
    if n > b.len() / 12 { return Err(NativeError::Parse("spent count")); }
    let mut v = Vec::with_capacity(n);
    for _ in 0..n { let val = r.u64()?; let l = r.u32()? as usize; if l > 10_000 { return Err(NativeError::Parse("spent script too large")); } v.push(TxOut { value: val, script: r.take(l)?.to_vec() }); }
    if r.i != b.len() { return Err(NativeError::Parse("spent trailing bytes")); }
    Ok(v)
}
/// C ABI used by the experimental Core harness. Returns 0 = authorized, 1 = rejected (see *detail), <0 = interface error.
/// # Safety
/// `tx`/`spent` must each point to `tx_len`/`spent_len` readable bytes for the duration of the call (checked non-null and
/// length-bounded before any read). `detail` may be null. No panic crosses the boundary (catch_unwind). No allocation exceeds
/// the declared input sizes (parser counts are bounded by remaining bytes).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bqs_ffi_verify_input(tx: *const u8, tx_len: usize, spent: *const u8, spent_len: usize, n_in: u32, detail: *mut u32) -> i32 {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> (i32, u32) {
        if tx.is_null() || spent.is_null() { return (-1, 0); }
        if tx_len == 0 || tx_len > MAX_TX_BYTES || spent_len > 16_000_000 { return (-2, 0); }
        // SAFETY: non-null and length-bounded per the documented caller contract.
        let txb = unsafe { std::slice::from_raw_parts(tx, tx_len) };
        // SAFETY: as above.
        let spb = unsafe { std::slice::from_raw_parts(spent, spent_len) };
        let t = match parse_tx(txb) { Ok(t) => t, Err(e) => return (-3, error_code(&e)) };
        let s = match parse_spent(spb) { Ok(s) => s, Err(e) => return (-4, error_code(&e)) };
        let cfg = ExpConfig { enabled: true, ..Default::default() };
        match verify_input_any(&cfg, &t, &s, n_in as usize) { Ok(()) => (0, 0), Err(e) => (1, error_code(&e)) }
    }));
    let (rc, d) = r.unwrap_or((-9, 0));
    // SAFETY: caller passes either null or a valid writable u32.
    if !detail.is_null() { unsafe { *detail = d; } }
    rc
}
