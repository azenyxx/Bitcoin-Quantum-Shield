//! BQS Shield v0.2 (BQS-001 CP8C) — current-consensus quantum-EXPOSURE assessment and DRY-RUN migration planning.
//! RESEARCH PROTOTYPE. Synthetic fixtures only. No signing, no private keys, no network, no broadcast.
//! Shield does NOT provide post-quantum spending protection; hash-hidden outputs only reduce long-exposure risk.
use ripemd::Ripemd160;
use secp256k1::PublicKey;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
pub mod lifecycle_metadata; // BQS V0.2 CP7 diagnostic-only module (no production call sites)

pub const FIXTURE_FORMAT: &str = "bqs-shield-fixture/v2";
pub const FIXTURE_FORMAT_V1: &str = "bqs-shield-fixture/v1"; // accepted (backward compatible input schema)
pub const REPORT_FORMAT: &str = "bqs-shield-report/v3";
pub const PLAN_FORMAT: &str = "bqs-shield-plan/v3";
pub const POLICY_FORMAT: &str = "bqs-shield-policy/v3";
pub const MAX_MONEY: u64 = 21_000_000 * 100_000_000;
pub const DUST_RELAY_FEE_SAT_PER_KVB: u64 = 3_000; // Bitcoin Core default relay policy (not consensus)
pub const MAX_STANDARD_TX_WEIGHT: u64 = 400_000; // relay policy (not consensus); Shield REJECTS plans above it (F-64)
pub const MAX_BLOCK_WEIGHT: u64 = 4_000_000; // consensus
// F-69 research-tool input limits (not Bitcoin rules)
pub const MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_UTXOS: usize = 20_000;
pub const MAX_EVIDENCE_ENTRIES: usize = 20_000;
pub const MAX_SCRIPT_BYTES: usize = 10_000;
pub const MAX_DESCRIPTORS: usize = 1_000;
pub const MAX_DESCRIPTOR_LEN: usize = 1_024;
pub const MAX_SOURCE_LEN: usize = 256;
pub const MAX_AGGREGATE_INPUT_BYTES: usize = MAX_INPUT_BYTES; // F-88: typed-API aggregate of all variable-length fields
pub const MAX_P2SH_REDEEM_BYTES: usize = 520; // consensus: MAX_SCRIPT_ELEMENT_SIZE (the redeemScript is a pushed element)
pub const MAX_STANDARD_P2WSH_SCRIPT_BYTES: usize = 3_600; // relay policy (not consensus)
pub const MAX_STANDARD_P2SH_SCRIPTSIG_BYTES: u64 = 1_650; // relay policy (not consensus)
pub const WARNING: &str = "RESEARCH PROTOTYPE - not a wallet. Risk categories are evidence-based classifications, not attack probabilities. Hash-hidden outputs reduce long-exposure risk only; spending any classical output reveals quantum-vulnerable authorization data before confirmation. No complete post-quantum protection is provided.";
pub const INDEP_OK: &str = "ESTABLISHED_AGAINST_SUPPLIED_EVIDENCE";
pub const INDEP_HASH_ONLY: &str = "NOT_ESTABLISHED_HASH_LEVEL_ONLY";

pub fn sha256(b: &[u8]) -> [u8; 32] { let mut o = [0u8; 32]; o.copy_from_slice(&Sha256::digest(b)); o }
pub fn hash160(b: &[u8]) -> [u8; 20] { let mut o = [0u8; 20]; o.copy_from_slice(&Ripemd160::digest(sha256(b))); o }
fn h20(b: &[u8]) -> [u8; 20] { let mut o = [0u8; 20]; o.copy_from_slice(b); o }
fn h32(b: &[u8]) -> [u8; 32] { let mut o = [0u8; 32]; o.copy_from_slice(b); o }

// ------------------------------------------------------------------ F-63 secp256k1 point validation (libsecp256k1 via pinned `secp256k1` crate)
/// Accepts ONLY 33-byte compressed (02/03) or 65-byte uncompressed (04) encodings of a valid curve point. Hybrid (06/07) is rejected.
pub fn parse_point(b: &[u8]) -> Option<PublicKey> {
    let shape = (b.len() == 33 && (b[0] == 2 || b[0] == 3)) || (b.len() == 65 && b[0] == 4);
    if !shape { return None; }
    PublicKey::from_slice(b).ok()
}
/// BIP340 lift_x: x-only key -> even-y point, if x is on the curve.
pub fn xonly_point(x: &[u8]) -> Option<PublicKey> { if x.len() != 32 { return None; } let mut c = vec![2u8]; c.extend_from_slice(x); PublicKey::from_slice(&c).ok() }
fn xcoord(p: &PublicKey) -> [u8; 32] { h32(&p.serialize()[1..]) }
/// All standard encodings of P and -P (same x). Exposure of P implies exposure of -P (dlog(-P) = -dlog(P)).
fn encodings(p: &PublicKey) -> [Vec<u8>; 4] {
    let c = p.serialize(); let mut n = c; n[0] ^= 1; let pn = PublicKey::from_slice(&n).expect("negation of a valid point is a valid point");
    [c.to_vec(), n.to_vec(), p.serialize_uncompressed().to_vec(), pn.serialize_uncompressed().to_vec()]
}

// ------------------------------------------------------------------ input model (strict schema; F-65/F-66/F-69)
#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct FixtureInput {
    pub format: String,
    pub synthetic: bool,
    #[serde(default)] pub evidence: Evidence,
    pub utxos: Vec<UtxoIn>,
    #[serde(default)] pub destination: Option<DestIn>,
    #[serde(default)] pub change: Option<DestIn>,
    #[serde(default)] pub descriptors: Vec<String>,
}
/// revealed_* = PUBLICLY disclosed data (exposure). known_scripts = PRIVATE wallet metadata (NOT exposure).
#[derive(Deserialize, Debug, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    #[serde(default)] pub source: String,
    #[serde(default)] pub revealed_pubkeys: Vec<String>,
    #[serde(default)] pub revealed_scripts: Vec<String>,
    #[serde(default)] pub known_scripts: Vec<String>,
}
#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct UtxoIn { pub txid: String, pub vout: u32, pub amount_sat: u64, pub script_pubkey: String, #[serde(default = "default_history")] pub history: String }
fn default_history() -> String { "incomplete".into() }
/// v2: `script` = redeemScript/witnessScript for P2SH/P2WSH destinations; `pubkey` = key for P2PKH/P2WPKH destinations (optional).
#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct DestIn { pub script_pubkey: String, #[serde(default)] pub amount_sat: Option<u64>, #[serde(default)] pub script: Option<String>, #[serde(default)] pub pubkey: Option<String> }

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum ShieldError {
    InvalidFixture(String), NotSynthetic, DuplicateOutpoint(String), InvalidHex(String), AmountOutOfRange(String), EmptySelection,
    MissingDestination, InvalidDestination(String), InvalidChange(String), DustOutput { amount_sat: u64, threshold_sat: u64 },
    InsufficientFunds { available_sat: u64, required_sat: u64 }, FeeExceedsValue { total_sat: u64, fee_sat: u64 }, Overflow(String),
    InvalidKey(String), InputTooLarge { what: String, limit: u64 }, PlanOverweight { weight_wu: u64, limit_wu: u64 },
}
impl ShieldError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidFixture(_) => "INVALID_FIXTURE", Self::NotSynthetic => "NOT_SYNTHETIC", Self::DuplicateOutpoint(_) => "DUPLICATE_OUTPOINT",
            Self::InvalidHex(_) => "INVALID_HEX", Self::AmountOutOfRange(_) => "AMOUNT_OUT_OF_RANGE", Self::EmptySelection => "EMPTY_SELECTION",
            Self::MissingDestination => "MISSING_DESTINATION", Self::InvalidDestination(_) => "INVALID_DESTINATION", Self::InvalidChange(_) => "INVALID_CHANGE",
            Self::DustOutput { .. } => "DUST_OUTPUT", Self::InsufficientFunds { .. } => "INSUFFICIENT_FUNDS", Self::FeeExceedsValue { .. } => "FEE_EXCEEDS_VALUE",
            Self::Overflow(_) => "OVERFLOW", Self::InvalidKey(_) => "INVALID_KEY", Self::InputTooLarge { .. } => "INPUT_TOO_LARGE", Self::PlanOverweight { .. } => "PLAN_OVERWEIGHT",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum History { Complete, Incomplete, None }
#[derive(Debug, Clone)]
pub struct Utxo { pub outpoint: String, pub amount_sat: u64, pub spk: Vec<u8>, pub history: History }

// ------------------------------------------------------------------ script classification (structural)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ScriptType { P2pk, P2pkh, P2sh, P2wpkh, P2wsh, P2tr, WitnessUnknown, BqsNativeExperimental, OpReturn, Nonstandard }
pub fn classify(s: &[u8]) -> ScriptType {
    let n = s.len();
    if (n == 35 && s[0] == 0x21 && (s[1] == 2 || s[1] == 3) && s[34] == 0xac) || (n == 67 && s[0] == 0x41 && s[1] == 4 && s[66] == 0xac) { return ScriptType::P2pk; }
    if n == 25 && s[..3] == [0x76, 0xa9, 0x14] && s[23..] == [0x88, 0xac] { return ScriptType::P2pkh; }
    if n == 23 && s[..2] == [0xa9, 0x14] && s[22] == 0x87 { return ScriptType::P2sh; }
    if n >= 1 && s[0] == 0x6a { return ScriptType::OpReturn; }
    if (4..=42).contains(&n) && (s[0] == 0 || (0x51..=0x60).contains(&s[0])) && s[1] as usize == n - 2 {
        let v = if s[0] == 0 { 0 } else { s[0] - 0x50 };
        return match (v, n - 2) {
            (0, 20) => ScriptType::P2wpkh, (0, 32) => ScriptType::P2wsh, (0, _) => ScriptType::Nonstandard, (1, 32) => ScriptType::P2tr,
            (3, 32) | (3, 40) => ScriptType::BqsNativeExperimental, _ => ScriptType::WitnessUnknown,
        };
    }
    ScriptType::Nonstandard
}
pub fn ops(s: &[u8]) -> Option<Vec<(u8, Vec<u8>)>> {
    let mut i = 0; let mut v = Vec::new();
    while i < s.len() {
        let op = s[i]; i += 1;
        let len = match op { 1..=75 => op as usize, 0x4c => { let l = *s.get(i)? as usize; i += 1; l }, 0x4d => { let l = u16::from_le_bytes([*s.get(i)?, *s.get(i + 1)?]) as usize; i += 2; l },
            0x4e => { if i + 4 > s.len() { return None; } let l = u32::from_le_bytes([s[i], s[i + 1], s[i + 2], s[i + 3]]) as usize; i += 4; l }, _ => { v.push((op, vec![])); continue; } };
        if i + len > s.len() { return None; }
        v.push((op, s[i..i + len].to_vec())); i += len;
    }
    Some(v)
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inner { SingleKey(Vec<u8>), Multisig { m: usize, keys: Vec<Vec<u8>> }, WrappedKeyHash([u8; 20]), Other }
/// Template SHAPE only; point validity is checked separately with parse_point (F-63).
pub fn is_key(d: &[u8]) -> bool { (d.len() == 33 && (d[0] == 2 || d[0] == 3)) || (d.len() == 65 && d[0] == 4) }
pub fn analyze_inner(s: &[u8]) -> Inner {
    if s.len() == 22 && s[0] == 0 && s[1] == 0x14 { return Inner::WrappedKeyHash(h20(&s[2..])); }
    let o = match ops(s) { Some(o) => o, None => return Inner::Other };
    if o.len() == 2 && is_key(&o[0].1) && o[1].0 == 0xac { return Inner::SingleKey(o[0].1.clone()); }
    if o.len() >= 4 && o[o.len() - 1].0 == 0xae && (0x51..=0x60).contains(&o[0].0) && (0x51..=0x60).contains(&o[o.len() - 2].0) {
        let m = (o[0].0 - 0x50) as usize; let n = (o[o.len() - 2].0 - 0x50) as usize; let keys: Vec<Vec<u8>> = o[1..o.len() - 2].iter().map(|x| x.1.clone()).collect();
        if keys.len() == n && m <= n && keys.iter().all(|k| is_key(k)) { return Inner::Multisig { m, keys }; }
    }
    Inner::Other
}
fn script_points(s: &[u8]) -> Vec<PublicKey> { ops(s).map(|o| o.into_iter().filter_map(|(_, d)| if d.len() == 33 || d.len() == 65 { parse_point(&d) } else { None }).collect()).unwrap_or_default() }

// ------------------------------------------------------------------ F-59 exposure index with provenance and key identity
/// Key identity: X = x-coordinate of a validated point (covers both encodings and the negation); H = unresolved key hash.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ident { X([u8; 32]), H([u8; 20]) }
impl Ident { pub fn label(&self) -> String { match self { Ident::X(x) => format!("x:{}", hex::encode(x)), Ident::H(h) => format!("hash160:{}", hex::encode(h)) } } }
#[derive(Debug, Clone, Default)]
pub struct EvidenceIndex {
    exposed_x: BTreeMap<[u8; 32], BTreeSet<String>>,
    exposed_h: BTreeMap<[u8; 20], [u8; 32]>,
    known_h: BTreeMap<[u8; 20], ([u8; 32], usize)>,
    rev_scripts: BTreeSet<Vec<u8>>,
    known160: BTreeMap<[u8; 20], Vec<u8>>,
    known256: BTreeMap<[u8; 32], Vec<u8>>,
    spk_count: BTreeMap<Vec<u8>, u32>,
    ident_count: BTreeMap<Ident, u32>,
    /// F-85: valid points pushed by UNRECOGNIZED revealed scripts: reported for review, NOT treated as confirmed exposure.
    possible_x: BTreeMap<[u8; 32], BTreeSet<String>>,
}
impl EvidenceIndex {
    fn add_known(&mut self, p: &PublicKey) { let x = xcoord(p); for e in encodings(p) { self.known_h.insert(hash160(&e), (x, e.len())); } }
    fn add_exposed(&mut self, p: &PublicKey, prov: &str) { self.add_known(p); let x = xcoord(p); self.exposed_x.entry(x).or_default().insert(prov.to_string()); for e in encodings(p) { self.exposed_h.insert(hash160(&e), x); } }
    pub fn resolve_h(&self, h: &[u8; 20]) -> Ident { match self.known_h.get(h) { Some((x, _)) => Ident::X(*x), None => Ident::H(*h) } }
    pub fn ident_exposure(&self, id: &Ident) -> Option<&BTreeSet<String>> { match id { Ident::X(x) => self.exposed_x.get(x), Ident::H(h) => self.exposed_h.get(h).and_then(|x| self.exposed_x.get(x)) } }
    pub fn is_x_exposed(&self, x: &[u8; 32]) -> bool { self.exposed_x.contains_key(x) }
    fn script_idents(&self, s: &[u8]) -> Vec<Ident> {
        let mut v: Vec<Ident> = match analyze_inner(s) {
            Inner::WrappedKeyHash(h) => vec![self.resolve_h(&h)],
            Inner::SingleKey(k) => parse_point(&k).map(|p| Ident::X(xcoord(&p))).into_iter().collect(),
            Inner::Multisig { keys, .. } => keys.iter().filter_map(|k| parse_point(k)).map(|p| Ident::X(xcoord(&p))).collect(),
            Inner::Other => vec![],
        };
        v.sort(); v.dedup(); v
    }
    pub fn script_of(&self, t: ScriptType, spk: &[u8]) -> Option<&Vec<u8>> {
        match t { ScriptType::P2sh => self.known160.get(&h20(&spk[2..22])), ScriptType::P2wsh => self.known256.get(&h32(&spk[2..34])), _ => None }
    }
    pub fn output_idents(&self, spk: &[u8]) -> Vec<Ident> {
        let t = classify(spk);
        match t {
            ScriptType::P2pk => parse_point(&spk[1..spk.len() - 1]).map(|p| Ident::X(xcoord(&p))).into_iter().collect(),
            ScriptType::P2tr => xonly_point(&spk[2..34]).map(|p| Ident::X(xcoord(&p))).into_iter().collect(),
            ScriptType::P2pkh => vec![self.resolve_h(&h20(&spk[3..23]))],
            ScriptType::P2wpkh => vec![self.resolve_h(&h20(&spk[2..22]))],
            ScriptType::P2sh | ScriptType::P2wsh => self.script_of(t, spk).map(|s| self.script_idents(s)).unwrap_or_default(),
            ScriptType::Nonstandard => match analyze_inner(spk) { Inner::Multisig { .. } => self.script_idents(spk), _ => vec![] },
            _ => vec![],
        }
    }
}

// ------------------------------------------------------------------ F-66 validated fixture (the only type accepted by scan/plan/policy_check)
/// Constructed ONLY through `Fixture::validate` / `load_fixture`. The synthetic marker is a research-input gate, NOT proof the data is synthetic.
#[derive(Debug, Clone)]
pub struct Fixture { input: FixtureInput, utxos: Vec<Utxo>, ix: EvidenceIndex }
/// F-85: keys of RECOGNIZED key-bearing templates only (single-key, CHECKMULTISIG; key-hash wrapper reveals no key). None = unrecognized.
fn template_points(s: &[u8]) -> Option<Vec<PublicKey>> {
    match analyze_inner(s) { Inner::SingleKey(k) => Some(parse_point(&k).into_iter().collect()), Inner::Multisig { keys, .. } => Some(keys.iter().filter_map(|k| parse_point(k)).collect()), Inner::WrappedKeyHash(_) => Some(vec![]), Inner::Other => None }
}
fn has_uncompressed_key(s: &[u8]) -> bool { ops(s).map(|o| o.iter().any(|(_, d)| d.len() == 65 && d[0] == 4)).unwrap_or(false) }
/// F-88: checked sum of every variable-length field of the typed input (bytes of strings as supplied).
pub fn aggregate_input_bytes(i: &FixtureInput) -> Option<u64> {
    let mut t: u64 = 0;
    let mut add = |n: usize| -> Option<()> { t = t.checked_add(n as u64)?; Some(()) };
    add(i.format.len())?; add(i.evidence.source.len())?;
    for v in [&i.evidence.revealed_pubkeys, &i.evidence.revealed_scripts, &i.evidence.known_scripts, &i.descriptors] { for x in v.iter() { add(x.len())?; } }
    for u in &i.utxos { add(u.txid.len())?; add(u.script_pubkey.len())?; add(u.history.len())?; }
    for d in [&i.destination, &i.change].into_iter().flatten() { add(d.script_pubkey.len())?; add(d.script.as_ref().map_or(0, |x| x.len()))?; add(d.pubkey.as_ref().map_or(0, |x| x.len()))?; }
    Some(t)
}
fn too_large(what: String, n: usize, max: usize) -> Result<(), ShieldError> { if n > max { Err(ShieldError::InputTooLarge { what, limit: max as u64 }) } else { Ok(()) } }
fn hexs(what: String, s: &str) -> Result<Vec<u8>, ShieldError> { too_large(what.clone(), s.len(), 2 * MAX_SCRIPT_BYTES)?; hex::decode(s).map_err(|_| ShieldError::InvalidHex(what)) }
impl Fixture {
    pub fn validate(input: FixtureInput) -> Result<Self, ShieldError> {
        if input.format != FIXTURE_FORMAT && input.format != FIXTURE_FORMAT_V1 { return Err(ShieldError::InvalidFixture(format!("format must be {} (or legacy {})", FIXTURE_FORMAT, FIXTURE_FORMAT_V1))); }
        if !input.synthetic { return Err(ShieldError::NotSynthetic); }
        too_large("utxos".into(), input.utxos.len(), MAX_UTXOS)?;
        too_large("evidence.revealed_pubkeys".into(), input.evidence.revealed_pubkeys.len(), MAX_EVIDENCE_ENTRIES)?;
        too_large("evidence.revealed_scripts".into(), input.evidence.revealed_scripts.len(), MAX_EVIDENCE_ENTRIES)?;
        too_large("evidence.known_scripts".into(), input.evidence.known_scripts.len(), MAX_EVIDENCE_ENTRIES)?;
        too_large("evidence.source".into(), input.evidence.source.len(), MAX_SOURCE_LEN)?;
        too_large("descriptors".into(), input.descriptors.len(), MAX_DESCRIPTORS)?;
        for (i, d) in input.descriptors.iter().enumerate() { too_large(format!("descriptors[{}]", i), d.len(), MAX_DESCRIPTOR_LEN)?; }
        // F-88: the typed API enforces the same aggregate bound as the JSON loader (the caller has already allocated the object).
        let agg_bytes = aggregate_input_bytes(&input).ok_or(ShieldError::Overflow("aggregate input size".into()))?;
        if agg_bytes > MAX_AGGREGATE_INPUT_BYTES as u64 { return Err(ShieldError::InputTooLarge { what: "aggregate variable-length input (typed API)".into(), limit: MAX_AGGREGATE_INPUT_BYTES as u64 }); }
        let mut seen = BTreeSet::new(); let mut utxos = Vec::with_capacity(input.utxos.len()); let mut agg: u64 = 0;
        for (i, u) in input.utxos.iter().enumerate() {
            if u.txid.len() != 64 || hex::decode(&u.txid).is_err() { return Err(ShieldError::InvalidHex(format!("utxos[{}].txid", i))); }
            let op = format!("{}:{}", u.txid.to_lowercase(), u.vout);
            if !seen.insert(op.clone()) { return Err(ShieldError::DuplicateOutpoint(op)); }
            if u.amount_sat > MAX_MONEY { return Err(ShieldError::AmountOutOfRange(format!("utxos[{}].amount_sat", i))); }
            agg = agg.checked_add(u.amount_sat).ok_or(ShieldError::Overflow("aggregate dataset amount".into()))?;
            if agg > MAX_MONEY { return Err(ShieldError::AmountOutOfRange("aggregate dataset amount exceeds MAX_MONEY".into())); }
            let history = match u.history.as_str() { "complete" => History::Complete, "incomplete" => History::Incomplete, "none" => History::None, _ => return Err(ShieldError::InvalidFixture(format!("utxos[{}].history: unsupported value", i))) };
            utxos.push(Utxo { outpoint: op, amount_sat: u.amount_sat, spk: hexs(format!("utxos[{}].script_pubkey", i), &u.script_pubkey)?, history });
        }
        for (role, d) in [("destination", &input.destination), ("change", &input.change)] {
            if let Some(d) = d {
                hexs(format!("{}.script_pubkey", role), &d.script_pubkey)?;
                if let Some(s) = &d.script { hexs(format!("{}.script", role), s)?; }
                if let Some(p) = &d.pubkey { too_large(format!("{}.pubkey", role), p.len(), 130)?; hex::decode(p).map_err(|_| ShieldError::InvalidHex(format!("{}.pubkey", role)))?; }
                if d.amount_sat.unwrap_or(0) > MAX_MONEY { return Err(ShieldError::AmountOutOfRange(format!("{}.amount_sat", role))); }
            }
        }
        let mut ix = EvidenceIndex::default();
        for (i, s) in input.evidence.revealed_pubkeys.iter().enumerate() {
            let b = hexs(format!("evidence.revealed_pubkeys[{}]", i), s)?;
            let p = parse_point(&b).ok_or_else(|| ShieldError::InvalidKey(format!("evidence.revealed_pubkeys[{}]: not a valid secp256k1 point in a supported encoding (02/03 compressed or 04 uncompressed)", i)))?;
            ix.add_exposed(&p, "revealed_pubkey");
        }
        for (i, s) in input.evidence.known_scripts.iter().enumerate() {
            let b = hexs(format!("evidence.known_scripts[{}]", i), s)?;
            for p in script_points(&b) { ix.add_known(&p); }
            ix.known160.insert(hash160(&b), b.clone()); ix.known256.insert(sha256(&b), b);
        }
        for (i, s) in input.evidence.revealed_scripts.iter().enumerate() {
            let b = hexs(format!("evidence.revealed_scripts[{}]", i), s)?;
            match template_points(&b) {
                Some(ps) => for p in ps { ix.add_exposed(&p, "revealed_script"); },
                None => for p in script_points(&b) { ix.possible_x.entry(xcoord(&p)).or_default().insert("unrecognized_revealed_script".into()); },
            }
            ix.rev_scripts.insert(b.clone()); ix.known160.insert(hash160(&b), b.clone()); ix.known256.insert(sha256(&b), b);
        }
        for u in &utxos {
            *ix.spk_count.entry(u.spk.clone()).or_insert(0) += 1;
            match classify(&u.spk) {
                ScriptType::P2pk => { if let Some(p) = parse_point(&u.spk[1..u.spk.len() - 1]) { ix.add_exposed(&p, "p2pk_output"); } }
                ScriptType::P2tr => { if let Some(p) = xonly_point(&u.spk[2..34]) { ix.add_exposed(&p, "p2tr_output_key"); } }
                ScriptType::Nonstandard => { if let Inner::Multisig { keys, .. } = analyze_inner(&u.spk) { for k in keys { if let Some(p) = parse_point(&k) { ix.add_exposed(&p, "bare_multisig_output"); } } } }
                _ => {}
            }
        }
        for d in &input.descriptors { if let Ok((_, kb)) = desc_key(d) { if let Some(p) = if kb.len() == 32 { xonly_point(&kb) } else { parse_point(&kb) } { ix.add_known(&p); } } }
        for u in &utxos { for id in ix.output_idents(&u.spk) { *ix.ident_count.entry(id).or_insert(0) += 1; } }
        Ok(Fixture { input, utxos, ix })
    }
    pub fn input(&self) -> &FixtureInput { &self.input }
    pub fn utxos(&self) -> &[Utxo] { &self.utxos }
    pub fn index(&self) -> &EvidenceIndex { &self.ix }
}
/// Size-checked (F-69) parse; JSON/schema errors report position and category only, never input content (F-65).
pub fn load_fixture(bytes: &[u8]) -> Result<(Fixture, String), ShieldError> {
    if bytes.len() > MAX_INPUT_BYTES { return Err(ShieldError::InputTooLarge { what: "input JSON".into(), limit: MAX_INPUT_BYTES as u64 }); }
    let input: FixtureInput = serde_json::from_slice(bytes).map_err(|e| ShieldError::InvalidFixture(format!("JSON/schema error at line {} column {} (category {:?}; content not echoed)", e.line(), e.column(), e.classify())))?;
    Ok((Fixture::validate(input)?, hex::encode(sha256(bytes))))
}

// ------------------------------------------------------------------ evidence + risk model
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Exposure { ConfirmedExposed, NotObservedExposed, PossiblyExposed, Unknown, Unsupported }
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Risk { Critical, High, Conditional, Unknown, Unsupported }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Confidence { High, Medium, Low }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Eligibility { Eligible, RequiresScript, Ineligible }
#[derive(Debug, Clone, Serialize)]
pub struct RiskDims { pub long_exposure: &'static str, pub short_exposure: &'static str, pub post_disclosure: &'static str, pub migration: &'static str, pub recovery_reorg: &'static str }
/// F-67: explicit multisig semantics. Slots count duplicate keys (one exposed key can satisfy several CHECKMULTISIG slots).
#[derive(Debug, Clone, Serialize)]
pub struct MultisigInfo { pub m: usize, pub n: usize, pub exposed_slots: usize, pub distinct_exposed_keys: usize, pub duplicate_key_slots: usize, pub threshold_reachable_under_a_q: bool, pub interpretation: &'static str }
#[derive(Debug, Clone, Serialize)]
pub struct Assessment {
    pub outpoint: String, pub amount_sat: u64, pub script_type: ScriptType, pub exposure: Exposure, pub exposure_provenance: Vec<String>, pub evidence_source: String,
    pub evidence_completeness: History, pub evidence_notes: Vec<String>, pub risk: Risk, pub confidence: Confidence, pub multisig: Option<MultisigInfo>, pub risk_dimensions: RiskDims,
    pub migration_eligibility: Eligibility, pub limitations: Vec<String>, pub recommended_action: &'static str,
}
#[derive(Debug, Clone, Serialize)]
pub struct ScanReport {
    pub format: &'static str, pub warning: &'static str, pub synthetic: bool, pub input_sha256: String, pub assumptions: Vec<&'static str>,
    pub summary_count: BTreeMap<String, u64>, pub summary_sat: BTreeMap<String, u64>, pub contradictions: Vec<String>, pub assessments: Vec<Assessment>,
}
const NA: &str = "NOT_ASSESSABLE: outside implemented scope; manual review required";
fn dims(t: ScriptType, e: Exposure) -> RiskDims {
    if matches!(t, ScriptType::WitnessUnknown | ScriptType::BqsNativeExperimental | ScriptType::OpReturn | ScriptType::Nonstandard) || e == Exposure::Unsupported {
        return RiskDims { long_exposure: NA, short_exposure: NA, post_disclosure: NA, migration: NA, recovery_reorg: NA };
    }
    let long = match (t, e) {
        (_, Exposure::ConfirmedExposed) => "EXPOSED_NOW: classical public key (or an authorization key) is known; under the A_q model (Shor) the key is recoverable while funds remain",
        (ScriptType::P2pkh | ScriptType::P2wpkh, _) => "HASH_HIDDEN (HASH160): protected only while the public key remains unrevealed",
        (ScriptType::P2sh, _) => "SCRIPT_HASH_HIDDEN (HASH160): depends on the unrevealed script and keys",
        (ScriptType::P2wsh, _) => "SCRIPT_HASH_HIDDEN (SHA-256): depends on the unrevealed script and keys",
        _ => "EXPOSED_BY_CONSTRUCTION",
    };
    RiskDims { long_exposure: long,
        short_exposure: "PUBLICATION_WINDOW: any spend reveals the key/script before confirmation; a sufficiently fast A_q could race the spend",
        post_disclosure: "AFTER_SPEND: outputs sharing the same key (any encoding) or script become CONFIRMED_EXPOSED",
        migration: "MIGRATION_SPEND_REVEALS_KEY: the migration transaction itself discloses the classical key; only safe while key recovery is slower than confirmation",
        recovery_reorg: "REORG_OR_STUCK_TX: reorganisation or a stuck migration extends the exposure window; rebroadcast the identical transaction" }
}
fn action(r: Risk) -> &'static str {
    match r {
        Risk::Critical => "PRIORITISE_MIGRATION: move to a fresh, never-reused hash-hidden output (risk reduction only); accept the publication-window risk",
        Risk::High => "REVIEW_AND_MIGRATE: resolve key/script reuse or partial exposure; migrate before further keys are revealed",
        Risk::Conditional => "PRESERVE_NON_EXPOSURE: do not reuse; spend only to migrate; keep key/script unrevealed",
        Risk::Unknown => "OBTAIN_EVIDENCE: supply complete history or the script; treat as potentially exposed",
        Risk::Unsupported => "MANUAL_REVIEW: Shield cannot assess this output",
    }
}
pub const ASSUMPTIONS: [&str; 7] = [
    "A_q: adversary can recover secp256k1 private keys from public keys (Shor); no timing assumption is made",
    "NOT_OBSERVED_EXPOSED never proves non-exposure; evidence is only what the fixture supplies",
    "Hash-hidden protection is conditional and ends when the key/script is revealed",
    "P2TR output keys are exposed by construction; a NUMS internal key does not remove key-path exposure",
    "Categories are classifications, not probabilities of attack; no market data is used",
    "Key identity is the x-coordinate of a validated point: exposure of P covers both encodings and the negation -P",
    "revealed_* evidence is public disclosure; known_scripts is private wallet metadata and is NOT treated as exposure",
];
fn join(s: &BTreeSet<String>) -> String { s.iter().cloned().collect::<Vec<_>>().join(", ") }
fn keyhash_verdict(prov: &BTreeSet<String>, reuse: bool, hist: History, notes: &mut Vec<String>) -> (Exposure, Risk, Confidence) {
    if !prov.is_empty() {
        notes.push(format!("key (any encoding, either point parity) publicly exposed via: {}", join(prov)));
        if prov.iter().any(|p| p != "revealed_pubkey") { notes.push("CROSS_TYPE_REUSE: the same key is exposed by another script/output type".into()); }
        return (Exposure::ConfirmedExposed, Risk::Critical, Confidence::High);
    }
    if reuse { notes.push("KEY_REUSED across multiple outputs (any spend reveals the key for all)".into()); return (Exposure::PossiblyExposed, Risk::High, Confidence::Medium); }
    if hist == History::Complete { notes.push("no exposure observed in supplied (claimed complete) history; NOT proof of non-exposure".into()); return (Exposure::NotObservedExposed, Risk::Conditional, Confidence::Medium); }
    notes.push("history incomplete/absent: non-exposure cannot be inferred".into()); (Exposure::Unknown, Risk::Unknown, Confidence::Low)
}
pub fn scan(f: &Fixture, input_sha: &str) -> Result<ScanReport, ShieldError> {
    use Exposure as X; use Risk as R; use Confidence as C; use Eligibility as G;
    let ix = &f.ix; let ev = &f.input.evidence; let mut contradictions = vec![];
    // F-87: the free-form evidence source is never echoed; a short SHA-256 identifier is emitted instead.
    let mut source = if ev.source.is_empty() { "fixture (no evidence source declared)".to_string() } else { format!("declared source (sha256:{})", &hex::encode(sha256(ev.source.as_bytes()))[..16]) };
    let mut downgrade = false;
    if ev.source.is_empty() && f.utxos.iter().any(|u| u.history == History::Complete) {
        contradictions.push("history 'complete' claimed without a declared evidence source: completeness downgraded to INCOMPLETE".into()); downgrade = true; source += " [completeness downgraded]";
    }
    let mut out = vec![];
    for u in &f.utxos {
        let t = classify(&u.spk); let mut notes: Vec<String> = vec![]; let mut lim: Vec<String> = vec!["Evidence limited to the supplied fixture; not blockchain-complete".into()];
        let hist = if downgrade && u.history == History::Complete { History::Incomplete } else { u.history };
        let reused_spk = ix.spk_count.get(&u.spk).copied().unwrap_or(0) > 1;
        let ids = ix.output_idents(&u.spk);
        let reused_id = ids.iter().any(|i| ix.ident_count.get(i).copied().unwrap_or(0) > 1);
        let prov: BTreeSet<String> = ids.iter().filter_map(|i| ix.ident_exposure(i)).flat_map(|s| s.iter().cloned()).collect();
        let reuse = reused_id || reused_spk;
        let mut ms: Option<MultisigInfo> = None;
        let (exp, risk, conf, elig) = match t {
            ScriptType::P2pk => if parse_point(&u.spk[1..u.spk.len() - 1]).is_some() { notes.push("public key is in the locking script".into()); (X::ConfirmedExposed, R::Critical, C::High, G::Eligible) }
                else { notes.push("INVALID_KEY: locking-script key is not a valid secp256k1 point; not spendable by CHECKSIG; not assessable".into()); (X::Unsupported, R::Unsupported, C::High, G::Ineligible) },
            ScriptType::P2tr => if xonly_point(&u.spk[2..34]).is_some() { notes.push("x-only output key is in the locking script; key-path spend needs only dlog(Q); NUMS internal key does not help".into()); (X::ConfirmedExposed, R::Critical, C::High, G::Eligible) }
                else { notes.push("INVALID_KEY: x-only output key is not on secp256k1; output not spendable".into()); (X::Unsupported, R::Unsupported, C::High, G::Ineligible) },
            ScriptType::P2pkh | ScriptType::P2wpkh => {
                let (e, r, c) = keyhash_verdict(&prov, reuse, hist, &mut notes);
                if t == ScriptType::P2pkh && !matches!(ids.first(), Some(Ident::X(_))) { lim.push("Key not present in supplied evidence: encoding (compressed/uncompressed) unknown".into()); }
                (e, r, c, G::Eligible)
            }
            ScriptType::P2sh | ScriptType::P2wsh => match ix.script_of(t, &u.spk).cloned() {
                None => { notes.push("script not supplied: spending conditions cannot be evaluated".into()); (X::Unknown, R::Unknown, C::Low, G::RequiresScript) }
                Some(s) if t == ScriptType::P2sh && s.len() > MAX_P2SH_REDEEM_BYTES => { notes.push("UNSPENDABLE (consensus): redeemScript exceeds the 520-byte stack-element limit; an outer hash match does not establish spendability".into()); (X::Unsupported, R::Unsupported, C::High, G::Ineligible) }
                Some(s) => {
                    let revealed = ix.rev_scripts.contains(&s);
                    notes.push(if revealed { "script publicly revealed (revealed_scripts): all keys it contains are treated as exposed".into() } else { "script known from private wallet metadata (known_scripts): not treated as public exposure".into() });
                    match analyze_inner(&s) {
                        Inner::WrappedKeyHash(_) if t == ScriptType::P2sh => {
                            let (e, r, c) = keyhash_verdict(&prov, reuse, hist, &mut notes);
                            if revealed && e != X::ConfirmedExposed && r != R::High { notes.push("redeem script revealed: key hash public (key itself not revealed)".into()); (X::PossiblyExposed, R::High, C::Medium, G::Eligible) } else { (e, r, c, G::Eligible) }
                        }
                        Inner::SingleKey(k) => match parse_point(&k) {
                            None => { notes.push("INVALID_KEY: script key is not a valid secp256k1 point".into()); (X::Unsupported, R::Unsupported, C::Low, G::Ineligible) }
                            Some(_) => if !prov.is_empty() { notes.push(format!("the script's key is publicly exposed via: {}", join(&prov))); (X::ConfirmedExposed, R::Critical, C::High, G::Eligible) }
                                else if revealed || reuse { if reuse { notes.push("KEY_REUSED across outputs".into()); } (X::PossiblyExposed, R::High, C::Medium, G::Eligible) }
                                else if hist == History::Complete { notes.push("no exposure observed in supplied history; NOT proof".into()); (X::NotObservedExposed, R::Conditional, C::Medium, G::Eligible) }
                                else { notes.push("history incomplete: non-exposure cannot be inferred".into()); (X::Unknown, R::Unknown, C::Low, G::Eligible) },
                        },
                        Inner::Multisig { m, keys } => {
                            let pts: Option<Vec<PublicKey>> = keys.iter().map(|k| parse_point(k)).collect();
                            match pts {
                                None => { notes.push("INVALID_KEY: multisig contains a key that is not a valid secp256k1 point".into()); (X::Unsupported, R::Unsupported, C::Low, G::Ineligible) }
                                Some(pts) => {
                                    let xs: Vec<[u8; 32]> = pts.iter().map(xcoord).collect();
                                    let exposed_slots = xs.iter().filter(|x| ix.is_x_exposed(x)).count();
                                    let distinct: BTreeSet<&[u8; 32]> = xs.iter().filter(|x| ix.is_x_exposed(x)).collect();
                                    let uniq: BTreeSet<&[u8; 32]> = xs.iter().collect();
                                    let reach = exposed_slots >= m;
                                    let info = MultisigInfo { m, n: xs.len(), exposed_slots, distinct_exposed_keys: distinct.len(), duplicate_key_slots: xs.len() - uniq.len(), threshold_reachable_under_a_q: reach,
                                        interpretation: if reach { "THRESHOLD_REACHABLE: exposed key slots >= m; spending authorization derivable under A_q" } else if exposed_slots > 0 { "PARTIAL_EXPOSURE: below threshold; NOT sufficient under A_q alone; remaining keys must stay unexposed" } else { "NO_EXPOSED_KEY_SLOTS_IN_SUPPLIED_EVIDENCE" } };
                                    notes.push(format!("{}-of-{} CHECKMULTISIG; exposed key slots {} (distinct exposed keys {}); duplicate key slots {}", m, xs.len(), exposed_slots, distinct.len(), info.duplicate_key_slots));
                                    ms = Some(info);
                                    if reach { (X::ConfirmedExposed, R::Critical, C::High, G::Eligible) }
                                    else if exposed_slots > 0 { (X::ConfirmedExposed, R::High, C::Medium, G::Eligible) }
                                    else if revealed || reuse { (X::PossiblyExposed, R::High, C::Medium, G::Eligible) }
                                    else if hist == History::Complete { (X::NotObservedExposed, R::Conditional, C::Medium, G::Eligible) }
                                    else { notes.push("history incomplete: non-exposure cannot be inferred".into()); (X::Unknown, R::Unknown, C::Low, G::Eligible) }
                                }
                            }
                        }
                        _ => { notes.push("script semantics outside implemented scope".into()); (X::Unsupported, R::Unsupported, C::Low, G::Ineligible) }
                    }
                }
            },
            ScriptType::WitnessUnknown => { notes.push("unknown witness version/program: anyone-can-spend under current consensus".into()); (X::Unsupported, R::Unsupported, C::High, G::Ineligible) }
            ScriptType::BqsNativeExperimental => { notes.push("BQS Native EXPERIMENTAL pattern (witness v3): NOT activated; anyone-can-spend on real nodes; never a Shield source or destination".into()); (X::Unsupported, R::Unsupported, C::High, G::Ineligible) }
            ScriptType::OpReturn => { notes.push("OP_RETURN: provably unspendable".into()); (X::Unsupported, R::Unsupported, C::High, G::Ineligible) }
            ScriptType::Nonstandard => { if matches!(analyze_inner(&u.spk), Inner::Multisig { .. }) { notes.push("bare CHECKMULTISIG recognized: its keys are indexed as publicly exposed (provenance bare_multisig_output); the spending policy itself is unsupported by Shield".into()); } else { notes.push("nonstandard/unrecognised script".into()); } (X::Unsupported, R::Unsupported, C::Low, G::Ineligible) }
        };
        // F-84: SegWit v0 spends with uncompressed keys are consensus-valid but non-standard (relay policy WITNESS_PUBKEYTYPE).
        let unc_wpkh = t == ScriptType::P2wpkh && ix.known_h.get(&h20(&u.spk[2..22])).map(|v| v.1 == 65).unwrap_or(false);
        let unc_wsh = t == ScriptType::P2wsh && ix.script_of(t, &u.spk).map(|s| has_uncompressed_key(s)).unwrap_or(false);
        let elig = if (unc_wpkh || unc_wsh) && elig == G::Eligible { notes.push("NON-STANDARD SPEND (relay policy WITNESS_PUBKEYTYPE, not consensus): uncompressed key in SegWit v0 authorization; excluded from migration planning".into()); G::Ineligible } else { elig };
        if u.history == History::None && exp == X::ConfirmedExposed { contradictions.push(format!("{}: history 'none' but exposure evidence present; exposure evidence takes precedence", u.outpoint)); }
        if reused_spk { notes.push("DESTINATION_REUSED: identical script_pubkey on multiple outputs".into()); }
        out.push(Assessment { outpoint: u.outpoint.clone(), amount_sat: u.amount_sat, script_type: t, exposure: exp, exposure_provenance: prov.into_iter().collect(), evidence_source: source.clone(), evidence_completeness: hist,
            evidence_notes: notes, risk, confidence: conf, multisig: ms, risk_dimensions: dims(t, exp), migration_eligibility: elig, limitations: lim, recommended_action: action(risk) });
    }
    let mut sc = BTreeMap::new(); let mut ss = BTreeMap::new();
    for a in &out { let k = format!("{:?}", a.risk).to_uppercase(); *sc.entry(k.clone()).or_insert(0u64) += 1; let e = ss.entry(k).or_insert(0u64); *e = e.checked_add(a.amount_sat).ok_or(ShieldError::Overflow("summary".into()))?; }
    Ok(ScanReport { format: REPORT_FORMAT, warning: WARNING, synthetic: f.input.synthetic, input_sha256: input_sha.to_string(), assumptions: ASSUMPTIONS.to_vec(), summary_count: sc, summary_sat: ss, contradictions, assessments: out })
}

// ------------------------------------------------------------------ F-60/F-61 destination authorization policy (restricted allowlist)
#[derive(Debug, Clone, Serialize)]
pub struct DestinationPolicy { pub role: &'static str, pub script_type: ScriptType, pub policy: String, pub key_independence: &'static str, pub keys: usize }
fn hx_dec(s: &str, what: &str) -> Result<Vec<u8>, String> { hex::decode(s).map_err(|_| format!("{}: invalid hex", what)) }
fn hashes_of_x(x: &[u8; 32]) -> Vec<[u8; 20]> { xonly_point(x).map(|p| encodings(&p).iter().map(|e| hash160(e)).collect()).unwrap_or_default() }
/// Allowlist: P2WPKH/P2PKH (key hash; optional verified pubkey), P2SH(P2WPKH | single-key | m-of-n), P2WSH(single-key | m-of-n),
/// each with VERIFIED matching inner script and VALID keys. Everything else is rejected. A script hash alone is not evidence of ownership.
pub fn check_destination(role: &'static str, d: &DestIn, f: &Fixture, others: &BTreeSet<Ident>) -> Result<(Vec<u8>, DestinationPolicy, BTreeSet<Ident>), String> {
    let ix = &f.ix;
    let spk = hx_dec(&d.script_pubkey, "script_pubkey")?;
    let t = classify(&spk);
    let inner = match &d.script { Some(s) => Some(hx_dec(s, "script")?), None => None };
    let pk = match &d.pubkey { Some(s) => { let b = hx_dec(s, "pubkey")?; let p = parse_point(&b).ok_or("INVALID_KEY: supplied pubkey is not a valid secp256k1 point in a supported encoding")?; Some((b, p)) } None => None };
    let keyhash = |h: [u8; 20], compressed_only: bool, pk: &Option<(Vec<u8>, PublicKey)>| -> Result<(Vec<Ident>, String, &'static str), String> {
        match pk {
            Some((b, p)) => {
                if hash160(b) != h { return Err("SCRIPT_COMMITMENT_MISMATCH: supplied pubkey does not hash to the destination key hash".into()); }
                if compressed_only && b.len() != 33 { return Err("UNSUPPORTED_DESTINATION_POLICY: witness key-hash destinations require a compressed key (policy)".into()); }
                Ok((vec![Ident::X(xcoord(p))], "single-key (key hash; key supplied and verified)".into(), INDEP_OK))
            }
            None => { let id = ix.resolve_h(&h); let ind = if matches!(id, Ident::X(_)) { INDEP_OK } else { INDEP_HASH_ONLY }; Ok((vec![id], "single-key (key hash)".into(), ind)) }
        }
    };
    let (ids, policy, indep): (Vec<Ident>, String, &'static str) = match t {
        ScriptType::P2pkh | ScriptType::P2wpkh => {
            if inner.is_some() { return Err("UNSUPPORTED_DESTINATION_POLICY: unexpected inner script for a key-hash destination".into()); }
            keyhash(h20(if t == ScriptType::P2pkh { &spk[3..23] } else { &spk[2..22] }), t == ScriptType::P2wpkh, &pk)?
        }
        ScriptType::P2sh | ScriptType::P2wsh => {
            let s = inner.ok_or("UNSUPPORTED_DESTINATION_POLICY: P2SH/P2WSH destination requires its inner script (requires the inner script); a script hash alone is not evidence of secure ownership")?;
            let commit_ok = if t == ScriptType::P2sh { hash160(&s)[..] == spk[2..22] } else { sha256(&s)[..] == spk[2..34] };
            if !commit_ok { return Err("SCRIPT_COMMITMENT_MISMATCH: inner script does not match the destination commitment".into()); }
            if t == ScriptType::P2sh && s.len() > MAX_P2SH_REDEEM_BYTES { return Err("UNSPENDABLE (consensus): P2SH redeemScript exceeds the 520-byte stack-element limit".into()); }
            if t == ScriptType::P2wsh && s.len() > MAX_STANDARD_P2WSH_SCRIPT_BYTES { return Err("UNSUPPORTED_DESTINATION_POLICY (relay policy, not consensus): witnessScript exceeds 3,600 bytes".into()); }
            match analyze_inner(&s) {
                Inner::WrappedKeyHash(h) if t == ScriptType::P2sh => keyhash(h, true, &pk)?,
                Inner::SingleKey(k) => { if t == ScriptType::P2wsh && k.len() != 33 { return Err("UNSUPPORTED_DESTINATION_POLICY (relay policy WITNESS_PUBKEYTYPE, not consensus): uncompressed key in a SegWit v0 witnessScript".into()); } let p = parse_point(&k).ok_or("INVALID_KEY: key in destination script is not a valid secp256k1 point")?; (vec![Ident::X(xcoord(&p))], "single-key CHECKSIG script".into(), INDEP_OK) }
                Inner::Multisig { m, keys } => {
                    let mut v = vec![]; for k in &keys { if t == ScriptType::P2wsh && k.len() != 33 { return Err("UNSUPPORTED_DESTINATION_POLICY (relay policy WITNESS_PUBKEYTYPE, not consensus): uncompressed key in a SegWit v0 witnessScript".into()); } let p = parse_point(k).ok_or("INVALID_KEY: key in destination multisig is not a valid secp256k1 point")?; v.push(Ident::X(xcoord(&p))); }
                    if t == ScriptType::P2sh && 1 + 74 * m as u64 + push_len(s.len() as u64) > MAX_STANDARD_P2SH_SCRIPTSIG_BYTES { return Err("UNSUPPORTED_DESTINATION_POLICY (relay policy, not consensus): P2SH multisig scriptSig would exceed 1,650 bytes".into()); }
                    v.sort(); v.dedup(); (v, format!("{}-of-{} CHECKMULTISIG script", m, keys.len()), INDEP_OK)
                }
                _ => return Err(match classify(&s) {
                    ScriptType::P2wsh | ScriptType::P2wpkh => "UNSUPPORTED_DESTINATION_POLICY: nested witness program inside P2SH/P2WSH is not supported",
                    ScriptType::P2tr | ScriptType::WitnessUnknown => "REJECTED: unactivated or unsupported witness program inside script",
                    ScriptType::BqsNativeExperimental => "REJECTED: experimental BQS Native program (not activated; anyone-can-spend on real nodes)",
                    _ => "UNSUPPORTED_DESTINATION_POLICY: unknown inner script (unconditional spending or unsupported authorization mechanism)",
                }.to_string()),
            }
        }
        ScriptType::P2pk => return Err("P2PK exposes the public key".into()),
        ScriptType::P2tr => return Err("P2TR output key is exposed by construction".into()),
        ScriptType::BqsNativeExperimental => return Err("BQS Native experimental output is not activated (anyone-can-spend on real nodes)".into()),
        ScriptType::WitnessUnknown => return Err("unknown/unactivated witness version".into()),
        ScriptType::OpReturn => return Err("OP_RETURN is unspendable".into()),
        ScriptType::Nonstandard => return Err("nonstandard script".into()),
    };
    if f.utxos.iter().any(|u| u.spk == spk) { return Err("destination reuses a script_pubkey present in the dataset".into()); }
    for id in &ids {
        if ix.ident_exposure(id).is_some() { return Err("destination key is publicly exposed in the supplied evidence".into()); }
        if ix.ident_count.contains_key(id) { return Err("destination key is already used by an output in the dataset".into()); }
        if others.contains(id) { return Err("destination and change share a key".into()); }
        match id {
            Ident::X(x) => for h in hashes_of_x(x) { let hi = Ident::H(h); if ix.ident_count.contains_key(&hi) || others.contains(&hi) { return Err("destination key matches another output's or the change's key hash (different script type or encoding)".into()); } },
            Ident::H(h) => for o in others { if let Ident::X(x) = o { if hashes_of_x(x).contains(h) { return Err("destination and change share a key (different script type or encoding)".into()); } } },
        }
    }
    let n = ids.len();
    Ok((spk, DestinationPolicy { role, script_type: t, policy, key_independence: indep, keys: n }, ids.into_iter().collect()))
}

// ------------------------------------------------------------------ F-62 conservative weight, F-64 enforcement, F-68 MoneyRange
fn varint_len(n: u64) -> u64 { if n < 0xfd { 1 } else if n <= 0xffff { 3 } else if n <= 0xffff_ffff { 5 } else { 9 } }
fn push_len(l: u64) -> u64 { l + if l <= 75 { 1 } else if l <= 255 { 2 } else { 3 } }
/// Upper-bound input weight (WU), segwit flag and basis. ECDSA sig <= 72 B DER + 1 sighash; Schnorr <= 64 + 1.
/// Unknown spending templates return None (never fabricated).
pub fn input_weight(t: ScriptType, spk: &[u8], ix: &EvidenceIndex) -> Option<(u64, bool, &'static str)> {
    let nonwit = |ss: u64| (36 + varint_len(ss) + ss + 4) * 4;
    match t {
        ScriptType::P2pk => Some((nonwit(74), false, "exact template: push(ECDSA sig <= 73 B)")),
        ScriptType::P2pkh => match ix.known_h.get(&h20(&spk[3..23])) {
            Some((_, l)) => Some((nonwit(74 + 1 + *l as u64), false, "key encoding known from evidence; ECDSA sig <= 73 B")),
            None => Some((nonwit(74 + 66), false, "key encoding unknown: 65-byte uncompressed key assumed (upper bound)")),
        },
        ScriptType::P2wpkh => Some((nonwit(0) + 1 + 74 + 34, true, "compressed key (required by standardness policy for P2WPKH spends); ECDSA sig <= 73 B")),
        ScriptType::P2tr => Some((nonwit(0) + 1 + 66, true, "key-path; Schnorr sig <= 65 B incl. sighash")),
        ScriptType::P2sh => {
            let s = ix.known160.get(&h20(&spk[2..22]))?; let l = s.len() as u64;
            if s.len() > MAX_P2SH_REDEEM_BYTES { return None; } // F-83: unspendable (consensus)
            match analyze_inner(s) {
                Inner::WrappedKeyHash(_) => Some((nonwit(23) + 1 + 74 + 34, true, "P2SH-P2WPKH, compressed key (policy)")),
                Inner::SingleKey(_) => Some((nonwit(74 + push_len(l)), false, "known redeem script (single key)")),
                Inner::Multisig { m, .. } => Some((nonwit(1 + 74 * m as u64 + push_len(l)), false, "known redeem script (multisig)")),
                Inner::Other => None,
            }
        }
        ScriptType::P2wsh => {
            let s = ix.known256.get(&h32(&spk[2..34]))?; let l = s.len() as u64; let ws = varint_len(l) + l;
            match analyze_inner(s) {
                Inner::SingleKey(_) => Some((nonwit(0) + 1 + 74 + ws, true, "known witness script (single key)")),
                Inner::Multisig { m, .. } => Some((nonwit(0) + varint_len(m as u64 + 2) + 1 + 74 * m as u64 + ws, true, "known witness script (multisig)")),
                _ => None,
            }
        }
        _ => None,
    }
}
/// Bitcoin Core GetDustThreshold (relay policy): (output size + assumed spend size) * dustRelayFee.
pub fn dust_threshold(spk: &[u8]) -> u64 {
    let out = 8 + varint_len(spk.len() as u64) + spk.len() as u64;
    let spend = if matches!(classify(spk), ScriptType::P2wpkh | ScriptType::P2wsh | ScriptType::P2tr | ScriptType::WitnessUnknown | ScriptType::BqsNativeExperimental) { 32 + 4 + 1 + (107 / 4) + 4 } else { 32 + 4 + 1 + 107 + 4 };
    (out + spend) * DUST_RELAY_FEE_SAT_PER_KVB / 1000
}
#[derive(Debug, Clone, Serialize)]
pub struct PlanInput { pub outpoint: String, pub amount_sat: u64, pub script_type: ScriptType, pub risk: Risk, pub est_weight_wu: u64, pub segwit: bool, pub estimate_basis: &'static str }
#[derive(Debug, Clone, Serialize)]
pub struct Excluded { pub outpoint: String, pub reason: String }
#[derive(Debug, Clone, Serialize)]
pub struct PlanOutput { pub role: &'static str, pub script_type: ScriptType, pub script_pubkey: String, pub amount_sat: u64, pub dust_threshold_sat: u64 }
#[derive(Debug, Clone, Serialize)]
pub struct Plan {
    pub format: &'static str, pub warning: &'static str, pub plan_status: &'static str, pub dry_run: bool, pub is_transaction: bool, pub input_sha256: String, pub fee_rate_sat_per_vb: u64,
    pub destination_policy: DestinationPolicy, pub change_policy: Option<DestinationPolicy>,
    pub selected_inputs: Vec<PlanInput>, pub excluded_inputs: Vec<Excluded>, pub outputs: Vec<PlanOutput>, pub total_input_sat: u64,
    pub weight_kind: &'static str, pub estimated_weight_wu: u64, pub estimated_vsize_vb: u64, pub relay_policy_limit_wu: u64, pub estimated_fee_sat: u64, pub destination_amount_sat: u64, pub change_amount_sat: u64,
    pub change_dropped_to_fee_sat: u64, pub conservation_holds: bool, pub dust_policy: &'static str, pub estimation_uncertainty: Vec<&'static str>,
    pub consensus_vs_policy: Vec<String>, pub migration_warnings: Vec<&'static str>,
}
pub const MIGRATION_WARNINGS: [&str; 7] = [
    "Spending a classical UTXO reveals its public key/script BEFORE confirmation (publication window).",
    "Once practical quantum key recovery exists, no migration of exposed classical outputs can be promised safe.",
    "Consolidating inputs links them and discloses all their keys in one transaction.",
    "The hash-hidden destination is protected only until it is itself spent; never reuse it.",
    "A reorganisation or stuck transaction extends the exposure window; rebroadcast the identical transaction, never a re-signed variant with new keys exposed.",
    "This is an ESTIMATE, not a signed or valid transaction; Shield never signs or broadcasts.",
    "Shield provides no post-quantum authorization; BQS Native/PQB outputs are not used.",
];
fn ck(a: Option<u64>, w: &str) -> Result<u64, ShieldError> { a.ok_or_else(|| ShieldError::Overflow(w.to_string())) }
pub fn plan(f: &Fixture, input_sha: &str, fee_rate: u64) -> Result<Plan, ShieldError> {
    let rep = scan(f, input_sha)?; let ix = &f.ix;
    let dest = f.input.destination.as_ref().ok_or(ShieldError::MissingDestination)?;
    if dest.amount_sat.unwrap_or(0) > MAX_MONEY { return Err(ShieldError::AmountOutOfRange("destination amount".into())); }
    let (dspk, dpol, dids) = check_destination("destination", dest, f, &BTreeSet::new()).map_err(ShieldError::InvalidDestination)?;
    let chg = match (&f.input.change, dest.amount_sat) {
        (Some(c), Some(_)) => {
            let (s, pol, _) = check_destination("change", c, f, &dids).map_err(ShieldError::InvalidChange)?;
            if s == dspk { return Err(ShieldError::InvalidChange("change equals destination".into())); }
            Some((s, pol))
        }
        (None, Some(_)) => return Err(ShieldError::InvalidChange("partial amount requires a change script".into())),
        _ => None,
    };
    let (mut sel, mut exc) = (vec![], vec![]);
    for (a, u) in rep.assessments.iter().zip(&f.utxos) {
        if a.migration_eligibility != Eligibility::Eligible { exc.push(Excluded { outpoint: a.outpoint.clone(), reason: format!("{:?}: {:?}", a.migration_eligibility, a.script_type) }); continue; }
        match input_weight(a.script_type, &u.spk, ix) {
            Some((w, seg, basis)) => sel.push(PlanInput { outpoint: a.outpoint.clone(), amount_sat: a.amount_sat, script_type: a.script_type, risk: a.risk, est_weight_wu: w, segwit: seg, estimate_basis: basis }),
            None => exc.push(Excluded { outpoint: a.outpoint.clone(), reason: "weight not estimable: spending template unknown".into() }),
        }
    }
    sel.sort_by(|a, b| a.outpoint.cmp(&b.outpoint));
    if sel.is_empty() { return Err(ShieldError::EmptySelection); }
    let mut total = 0u64; for i in &sel { total = ck(total.checked_add(i.amount_sat), "input sum")?; }
    if total > MAX_MONEY { return Err(ShieldError::AmountOutOfRange("aggregate selected inputs exceed MAX_MONEY".into())); }
    let any_seg = sel.iter().any(|i| i.segwit); let legacy = sel.iter().filter(|i| !i.segwit).count() as u64;
    let outw = |s: &[u8]| (8 + varint_len(s.len() as u64) + s.len() as u64) * 4;
    let weight_for = |nout: u64, extra: u64| -> Result<u64, ShieldError> {
        let mut w = (4 + varint_len(sel.len() as u64) + varint_len(nout) + 4) * 4 + outw(&dspk) + extra;
        for i in &sel { w = ck(w.checked_add(i.est_weight_wu), "weight")?; }
        // segwit serialisation: marker+flag (2 WU) and a 1-byte empty witness stack per non-witness input
        if any_seg { w += 2 + legacy; }
        Ok(w)
    };
    let fee_of = |w: u64| -> Result<u64, ShieldError> { ck(w.div_ceil(4).checked_mul(fee_rate), "fee") };
    let ddust = dust_threshold(&dspk);
    let dout = |a: u64| PlanOutput { role: "destination", script_type: dpol.script_type, script_pubkey: hex::encode(&dspk), amount_sat: a, dust_threshold_sat: ddust };
    let (w, fee, damt, camt, dropped, outputs) = match (dest.amount_sat, &chg) {
        (None, _) => {
            let w = weight_for(1, 0)?; let fee = fee_of(w)?;
            if fee >= total { return Err(ShieldError::FeeExceedsValue { total_sat: total, fee_sat: fee }); }
            let d = total - fee; if d < ddust { return Err(ShieldError::DustOutput { amount_sat: d, threshold_sat: ddust }); }
            (w, fee, d, 0, 0, vec![dout(d)])
        }
        (Some(amt), Some((cs, cp))) => {
            if amt < ddust { return Err(ShieldError::DustOutput { amount_sat: amt, threshold_sat: ddust }); }
            let w2 = weight_for(2, outw(cs))?; let fee2 = fee_of(w2)?; let need = ck(amt.checked_add(fee2), "amount+fee")?;
            if need > total {
                let w1 = weight_for(1, 0)?; let fee1 = fee_of(w1)?; let need1 = ck(amt.checked_add(fee1), "amount+fee")?;
                if need1 > total { return Err(ShieldError::InsufficientFunds { available_sat: total, required_sat: need1 }); }
                let drop = total - need1; (w1, fee1 + drop, amt, 0, drop, vec![dout(amt)])
            } else {
                let c = total - need; let cd = dust_threshold(cs);
                if c < cd { let w1 = weight_for(1, 0)?; let fee1 = fee_of(w1)?; let drop = total - amt - fee1; (w1, fee1 + drop, amt, 0, drop, vec![dout(amt)]) }
                else { (w2, fee2, amt, c, 0, vec![dout(amt), PlanOutput { role: "change", script_type: cp.script_type, script_pubkey: hex::encode(cs), amount_sat: c, dust_threshold_sat: cd }]) }
            }
        }
        (Some(_), None) => unreachable!(),
    };
    if w > MAX_STANDARD_TX_WEIGHT { return Err(ShieldError::PlanOverweight { weight_wu: w, limit_wu: MAX_STANDARD_TX_WEIGHT }); }
    let mut outsum = 0u64; for o in &outputs { if o.amount_sat > MAX_MONEY { return Err(ShieldError::AmountOutOfRange(format!("{} output", o.role))); } outsum = ck(outsum.checked_add(o.amount_sat), "output sum")?; }
    if outsum > MAX_MONEY { return Err(ShieldError::AmountOutOfRange("aggregate outputs exceed MAX_MONEY".into())); }
    let conservation = ck(outsum.checked_add(fee), "conservation")? == total;
    if !conservation { return Err(ShieldError::Overflow("conservation invariant violated".into())); }
    let cvp = vec![format!("consensus: block weight <= {} WU; each output and the output sum within [0, MAX_MONEY]; sum(outputs) <= sum(inputs)", MAX_BLOCK_WEIGHT),
        format!("relay policy (not consensus): standard tx weight <= {} WU - Shield REJECTS larger plans (PLAN_OVERWEIGHT); dust thresholds per Core GetDustThreshold", MAX_STANDARD_TX_WEIGHT)];
    Ok(Plan { format: PLAN_FORMAT, warning: WARNING, plan_status: "READY_DRY_RUN_ESTIMATE", dry_run: true, is_transaction: false, input_sha256: input_sha.to_string(), fee_rate_sat_per_vb: fee_rate,
        destination_policy: dpol.clone(), change_policy: chg.map(|c| c.1), selected_inputs: sel, excluded_inputs: exc, outputs, total_input_sat: total,
        weight_kind: "UPPER_BOUND_ESTIMATE", estimated_weight_wu: w, estimated_vsize_vb: w.div_ceil(4), relay_policy_limit_wu: MAX_STANDARD_TX_WEIGHT, estimated_fee_sat: fee, destination_amount_sat: damt, change_amount_sat: camt,
        change_dropped_to_fee_sat: dropped, conservation_holds: conservation, dust_policy: "Bitcoin Core GetDustThreshold with dustRelayFee 3000 sat/kvB (relay policy, not consensus)",
        estimation_uncertainty: vec!["upper bound: ECDSA signatures assumed 73 B incl. sighash (low-R signatures are smaller)", "P2PKH keys absent from evidence assumed uncompressed (65 B)", "P2WPKH/P2SH-P2WPKH keys compressed (standardness policy)", "Schnorr signatures assumed 65 B", "P2SH/P2WSH only for known single-key, multisig and P2SH-P2WPKH scripts; unknown templates are excluded, never estimated"],
        consensus_vs_policy: cvp, migration_warnings: MIGRATION_WARNINGS.to_vec() })
}

// ------------------------------------------------------------------ key-exposure prevention (policy check); F-65 strict descriptor allowlist
#[derive(Debug, Clone, Serialize)]
pub struct Finding { pub code: &'static str, pub severity: &'static str, pub subject: String, pub detail: String }
#[derive(Debug, Clone, Serialize)]
pub struct PolicyReport { pub format: &'static str, pub warning: &'static str, pub input_sha256: String, pub findings: Vec<Finding>, pub limitations: Vec<&'static str> }
/// Recognised private formats (not exhaustive): extended private keys ("prv"), WIF (base58 runs of 51 chars starting 5/9 or 52 chars starting K/L/c).
pub fn looks_private(d: &str) -> bool {
    if d.to_ascii_lowercase().contains("prv") { return true; }
    const B58: &str = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    let mut run = String::new();
    for c in d.chars().chain(std::iter::once(' ')) {
        if B58.contains(c) { run.push(c); continue; }
        if (run.len() == 51 && run.starts_with(['5', '9'])) || (run.len() == 52 && run.starts_with(['K', 'L', 'c'])) { return true; }
        run.clear();
    }
    false
}
/// Positive allowlist: pk(K) pkh(K) wpkh(Kc) sh(wpkh(Kc)) tr(X) with literal validated keys and an optional 8-char checksum (not verified).
pub fn desc_key(d: &str) -> Result<(ScriptType, Vec<u8>), &'static str> {
    if looks_private(d) { return Err("PRIVATE_MATERIAL_REJECTED"); }
    let (body, cks) = match d.split_once('#') { Some((b, c)) => (b, Some(c)), None => (d, None) };
    if let Some(c) = cks { if c.len() != 8 || !c.chars().all(|ch| ch.is_ascii_alphanumeric()) { return Err("UNSUPPORTED_DESCRIPTOR_FORM"); } }
    if body.contains("pub") || body.contains('/') || body.contains('[') || body.contains('*') || body.contains('<') { return Err("XPUB_OR_DERIVATION_NOT_ACCEPTED"); }
    let forms = [("sh(wpkh(", "))", ScriptType::P2sh), ("pkh(", ")", ScriptType::P2pkh), ("wpkh(", ")", ScriptType::P2wpkh), ("tr(", ")", ScriptType::P2tr), ("pk(", ")", ScriptType::P2pk)];
    for (pre, suf, t) in forms {
        if let Some(k) = body.strip_prefix(pre).and_then(|r| r.strip_suffix(suf)) {
            if k.is_empty() || !k.chars().all(|c| c.is_ascii_hexdigit()) { return Err("UNKNOWN_DESCRIPTOR_SEMANTICS"); }
            let kb = hex::decode(k).map_err(|_| "UNKNOWN_DESCRIPTOR_SEMANTICS")?;
            let ok = match t { ScriptType::P2tr => xonly_point(&kb).is_some(), ScriptType::P2wpkh | ScriptType::P2sh => kb.len() == 33 && parse_point(&kb).is_some(), _ => parse_point(&kb).is_some() };
            return if ok { Ok((t, kb)) } else { Err("INVALID_PUBLIC_KEY") };
        }
    }
    Err("UNKNOWN_DESCRIPTOR_SEMANTICS")
}
pub fn policy_check(f: &Fixture, input_sha: &str) -> Result<PolicyReport, ShieldError> {
    let ix = &f.ix; let rep = scan(f, input_sha)?; let mut fs = vec![];
    for (s, n) in &ix.spk_count { if *n > 1 { fs.push(Finding { code: "REUSED_DESTINATION", severity: "HIGH", subject: hex::encode(s), detail: format!("script_pubkey used by {} outputs", n) }); } }
    for (id, n) in &ix.ident_count { if *n > 1 { fs.push(Finding { code: "REUSED_PUBKEY", severity: "HIGH", subject: id.label(), detail: format!("key identity used by {} outputs (any encoding / script type)", n) }); } }
    for (x, p) in &ix.possible_x { if !ix.exposed_x.contains_key(x) { fs.push(Finding { code: "POSSIBLE_KEY_IN_UNRECOGNIZED_SCRIPT", severity: "REVIEW", subject: format!("x:{}", hex::encode(x)), detail: format!("valid point pushed by an unrecognized revealed script ({}); not treated as confirmed exposure", join(p)) }); } }
    for a in &rep.assessments {
        if a.script_type == ScriptType::P2tr && a.exposure == Exposure::ConfirmedExposed { fs.push(Finding { code: "TAPROOT_OUTPUT_KEY_EXPOSED", severity: "CRITICAL", subject: a.outpoint.clone(), detail: "output key exposed by construction".into() }); }
        else if let Some(m) = &a.multisig {
            if m.threshold_reachable_under_a_q { fs.push(Finding { code: "MULTISIG_THRESHOLD_EXPOSED", severity: "CRITICAL", subject: a.outpoint.clone(), detail: format!("{} exposed key slots >= threshold {}", m.exposed_slots, m.m) }); }
            else if m.exposed_slots > 0 { fs.push(Finding { code: "MULTISIG_PARTIAL_EXPOSURE", severity: "HIGH", subject: a.outpoint.clone(), detail: format!("{} of {} required key slots exposed; not sufficient alone under A_q", m.exposed_slots, m.m) }); }
        }
        else if a.exposure == Exposure::ConfirmedExposed { fs.push(Finding { code: "EXPOSED_CLASSICAL_KEY", severity: "CRITICAL", subject: a.outpoint.clone(), detail: format!("provenance: {}", a.exposure_provenance.join(", ")) }); }
        if a.evidence_notes.iter().any(|n| n.contains("revealed_scripts")) { fs.push(Finding { code: "REVEALED_SCRIPT", severity: "HIGH", subject: a.outpoint.clone(), detail: "script publicly disclosed".into() }); }
        if a.risk == Risk::Unsupported { fs.push(Finding { code: "UNKNOWN_SCRIPT_SEMANTICS", severity: "REVIEW", subject: a.outpoint.clone(), detail: format!("{:?}", a.script_type) }); }
    }
    let mut dkeys: BTreeMap<[u8; 32], u32> = BTreeMap::new();
    for (i, d) in f.input.descriptors.iter().enumerate() {
        match desc_key(d) {
            Err(code) => fs.push(Finding { code, severity: if code == "PRIVATE_MATERIAL_REJECTED" { "CRITICAL" } else { "REVIEW" }, subject: format!("descriptor[{}]", i), detail: "not processed (content not echoed)".into() }),
            Ok((t, kb)) => {
                let x = match if kb.len() == 32 { xonly_point(&kb) } else { parse_point(&kb) } { Some(p) => xcoord(&p), None => continue };
                *dkeys.entry(x).or_insert(0) += 1;
                if t == ScriptType::P2tr || t == ScriptType::P2pk { fs.push(Finding { code: if t == ScriptType::P2tr { "TAPROOT_OUTPUT_KEY_EXPOSED" } else { "EXPOSED_CLASSICAL_KEY" }, severity: "CRITICAL", subject: format!("descriptor[{}]", i), detail: "key exposed in output script by construction".into() }); }
                else if ix.is_x_exposed(&x) { fs.push(Finding { code: "EXPOSED_CLASSICAL_KEY", severity: "CRITICAL", subject: format!("descriptor[{}]", i), detail: "descriptor key appears in public exposure evidence".into() }); }
            }
        }
    }
    for (x, n) in &dkeys { if *n > 1 { fs.push(Finding { code: "REUSED_PUBKEY", severity: "HIGH", subject: format!("x:{}", hex::encode(x)), detail: format!("same key in {} descriptors", n) }); } }
    if let Some(d) = &f.input.destination { if let Err(e) = check_destination("destination", d, f, &BTreeSet::new()) { fs.push(Finding { code: "UNSUPPORTED_DESTINATION_POLICY", severity: "HIGH", subject: "destination".into(), detail: e }); } }
    Ok(PolicyReport { format: POLICY_FORMAT, warning: WARNING, input_sha256: input_sha.to_string(), findings: fs,
        limitations: vec!["A descriptor cannot prove that a key was never exposed elsewhere", "Wallet metadata is not blockchain history", "xpubs, derivation paths and private material are not accepted", "Descriptor checksums are not verified", "Private-material detection covers recognised formats only (not every possible secret encoding)"] })
}

/// Synthetic fixture builders (tests, benchmarks, examples). Keys are label-derived VALID secp256k1 points; NOT real keys; never fund.
pub mod synth {
    use super::*;
    fn valid_from(tag: &str) -> Vec<u8> {
        let mut c = 0u32;
        loop { let pre = if c == 0 { tag.to_string() } else { format!("{}|{}", tag, c) }; let mut v = vec![0x02]; v.extend_from_slice(&sha256(pre.as_bytes())); if parse_point(&v).is_some() { return v; } c += 1; }
    }
    /// CP7-compatible preimage; first valid candidate (CP7 used the first candidate unconditionally, ~50% invalid points: F-63).
    pub fn key(l: &str) -> Vec<u8> { valid_from(&format!("BQS-CP7-SYNTHETIC-KEY|{}", l)) }
    pub fn invalid_key(l: &str) -> Vec<u8> { let mut c = 0u32; loop { let mut v = vec![0x02]; v.extend_from_slice(&sha256(format!("BQS-CP8C-INVALID|{}|{}", l, c).as_bytes())); if parse_point(&v).is_none() { return v; } c += 1; } }
    pub fn uncompressed(k: &[u8]) -> Vec<u8> { parse_point(k).expect("valid key").serialize_uncompressed().to_vec() }
    pub fn negated(k: &[u8]) -> Vec<u8> { let mut c = parse_point(k).expect("valid key").serialize().to_vec(); c[0] ^= 1; c }
    pub fn xonly(k: &[u8]) -> Vec<u8> { parse_point(k).expect("valid key").serialize()[1..].to_vec() }
    pub fn txid(l: &str) -> String { hex::encode(sha256(format!("BQS-CP7-SYNTHETIC-TXID|{}", l).as_bytes())) }
    fn push(d: &[u8]) -> Vec<u8> { [vec![d.len() as u8], d.to_vec()].concat() }
    pub fn p2pk(k: &[u8]) -> Vec<u8> { [push(k), vec![0xac]].concat() }
    pub fn p2pkh(k: &[u8]) -> Vec<u8> { [vec![0x76, 0xa9, 0x14], hash160(k).to_vec(), vec![0x88, 0xac]].concat() }
    pub fn p2wpkh(k: &[u8]) -> Vec<u8> { [vec![0x00, 0x14], hash160(k).to_vec()].concat() }
    pub fn p2sh(s: &[u8]) -> Vec<u8> { [vec![0xa9, 0x14], hash160(s).to_vec(), vec![0x87]].concat() }
    pub fn p2wsh(s: &[u8]) -> Vec<u8> { [vec![0x00, 0x20], sha256(s).to_vec()].concat() }
    pub fn p2tr(l: &str) -> Vec<u8> { let k = valid_from(&format!("BQS-CP8C-TR|{}", l)); p2tr_x(&k[1..]) }
    pub fn p2tr_x(x: &[u8]) -> Vec<u8> { [vec![0x51, 0x20], x.to_vec()].concat() }
    pub fn single(k: &[u8]) -> Vec<u8> { p2pk(k) }
    pub fn multisig(m: u8, ks: &[Vec<u8>]) -> Vec<u8> { let mut s = vec![0x50 + m]; for k in ks { s.extend_from_slice(&push(k)); } s.push(0x50 + ks.len() as u8); s.push(0xae); s }
    pub fn wrapped_wpkh(k: &[u8]) -> Vec<u8> { p2wpkh(k) }
}
