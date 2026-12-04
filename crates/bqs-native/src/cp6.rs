//! BQS CP6: Level-3 fixtures, BQS-320-HIGH tests, ACVP completeness, parser corpus, benchmarks. SYNTHETIC / NON-PRODUCTION.
use super::{h, keys, p2wpkh_like, T};
use bqs_native::*;
use bqs_pqcrypto::{self as pq, AlgId, PqError};
use sha2::{Digest, Sha256};
use std::time::Instant;

pub const ACVP_SUBSET_SHA256: &str = "d496422a89d15674b08be279dd7b89a732310f272412cdcaa33dad444d27656e";
const A256: AlgId = AlgId::SlhDsaSha2_256s;
fn en() -> ExpConfig { ExpConfig { enabled: true, ..Default::default() } }

/// F-44: exact group set {19,23,31,33}, parameter sets, interfaces, 14 cases each, 8 accepts / 48 rejects.
pub fn acvp_check(js: &str) -> Result<(u32, u32), String> {
    let v: serde_json::Value = serde_json::from_str(js).map_err(|e| format!("json: {}", e))?;
    let groups = v["testGroups"].as_array().ok_or("no testGroups")?;
    let want = [(19u64, "SLH-DSA-SHA2-128s", "external"), (23, "SLH-DSA-SHA2-256s", "external"), (31, "SLH-DSA-SHA2-128s", "internal"), (33, "SLH-DSA-SHA2-256s", "internal")];
    if groups.len() != 4 { return Err(format!("expected 4 groups, got {}", groups.len())); }
    let (mut acc, mut rej) = (0u32, 0u32);
    for (g, (id, ps, iface)) in groups.iter().zip(want.iter()) {
        if g["tgId"].as_u64() != Some(*id) || g["parameterSet"].as_str() != Some(*ps) || g["signatureInterface"].as_str() != Some(*iface) { return Err(format!("group mismatch at tg{}", id)); }
        let tests = g["tests"].as_array().ok_or("no tests")?;
        if tests.len() != 14 { return Err(format!("tg{} has {} cases", id, tests.len())); }
        let alg = AlgId::from_name(ps).ok_or("alg")?;
        for tc in tests {
            let d = |k: &str| -> Result<Vec<u8>, String> { hex::decode(tc[k].as_str().unwrap_or("")).map_err(|e| e.to_string()) };
            let exp = tc["testPassed"].as_bool().ok_or("testPassed")?;
            let r = if *iface == "internal" { pq::verify_internal(alg, &d("pk")?, &d("message")?, &d("signature")?) } else { pq::verify(alg, &d("pk")?, &d("message")?, &d("context")?, &d("signature")?) };
            if r.is_ok() != exp { return Err(format!("tg{} tc{} mismatch", id, tc["tcId"])); }
            if exp { acc += 1 } else { rej += 1 }
        }
    }
    if (acc, rej) != (8, 48) { return Err(format!("distribution {}/{} != 8/48", acc, rej)); }
    Ok((acc, rej))
}
pub struct Tree { pub sk: Vec<u8>, pub leaf: Vec<u8>, pub ctrl: Vec<u8>, pub spk: Vec<u8> }
pub fn tree320(label: &str) -> Tree {
    let (ka, kb) = (keys(A256, label), keys(A256, &format!("{}-B", label)));
    let (la_s, lb_s) = (leaf_script(A256, &ka.pk), leaf_script(A256, &kb.pk));
    let (la, lb) = (leaf_hash_320(LEAF_VERSION_320, &la_s), leaf_hash_320(LEAF_VERSION_320, &lb_s));
    let (root, paths) = merkle_320(&[la, lb]);
    Tree { sk: ka.sk, leaf: la_s, ctrl: control_block_320(LEAF_VERSION_320, &paths[0]), spk: native_spk_320(&root) }
}
pub fn tree256(label: &str) -> Tree {
    let k = keys(A256, label); let l = leaf_script(A256, &k.pk); let lh = leaf_hash(LEAF_VERSION_PQ, &l); let (root, paths) = merkle(&[lh]);
    Tree { sk: k.sk, ctrl: control_block(LEAF_VERSION_PQ, &paths[0]), spk: native_spk(&root), leaf: l }
}
pub fn p2wsh_op1() -> Vec<u8> { let mut s = vec![0x00, 0x20]; s.extend_from_slice(&Sha256::digest([0x51u8])); s }
pub fn mk_tx(spks: &[Vec<u8>], tag: &str) -> (Tx, Vec<TxOut>) {
    let inputs = (0..spks.len()).map(|i| TxIn { prev_txid: h(&format!("BQS-CP6-SYNTHETIC-PREVOUT|{}|{}", tag, i)), prev_vout: i as u32, script_sig: vec![], sequence: 0xffff_fffd, witness: vec![] }).collect();
    let spent: Vec<TxOut> = spks.iter().enumerate().map(|(i, s)| TxOut { value: 50_000 + 1_000 * i as u64, script: s.clone() }).collect();
    let total: u64 = spent.iter().map(|o| o.value).sum();
    (Tx { version: 2, locktime: 0, inputs, outputs: vec![TxOut { value: 30_000, script: p2wpkh_like("BQS-CP6-synthetic-recipient") }, TxOut { value: total - 32_000, script: p2wpkh_like("BQS-CP6-synthetic-change") }] }, spent)
}
pub fn sign320(t: &Tree, tx: &mut Tx, spent: &[TxOut]) {
    let sigs: Vec<(usize, Vec<u8>)> = (0..tx.inputs.len()).filter(|&i| spent[i].script == t.spk).map(|i| (i, sign_input_320(&t.sk, tx, spent, i, &t.leaf).unwrap())).collect();
    for (i, s) in sigs { tx.inputs[i].witness = vec![s, t.leaf.clone(), t.ctrl.clone()]; }
    for i in 0..tx.inputs.len() { if spent[i].script == p2wsh_op1() { tx.inputs[i].witness = vec![vec![0x51]]; } }
}
/// `expect` = transaction/input validity as judged by Core (all inputs); `rust_expect` = verdict within the Rust verifier's scope
/// (verify_tx checks ONLY OP_3 native inputs; conventional inputs are Core's responsibility). CP6 run-1 defect fix.
pub struct Job { pub kind: &'static str, pub label: String, pub expect: bool, pub rust_expect: bool, pub n: usize, pub tx: Tx, pub spent: Vec<TxOut> }
pub struct PJob { pub label: &'static str, pub expect: bool, pub bytes: Vec<u8> }
fn job(kind: &'static str, label: &str, expect: bool, n: usize, tx: &Tx, sp: &[TxOut]) -> Job { Job { kind, label: label.to_string(), expect, rust_expect: expect, n, tx: tx.clone(), spent: sp.to_vec() } }
pub fn build_jobs() -> (Vec<Job>, Vec<PJob>) {
    let mut j = Vec::new(); let t3 = tree320("CP6-H320-A"); let r2 = tree256("CP6-REF-A");
    let (mut rt, rs) = mk_tx(&[r2.spk.clone()], "ref1"); let sig = sign_input(A256, &r2.sk, &rt, &rs, 0, &r2.leaf).unwrap();
    rt.inputs[0].witness = vec![sig, r2.leaf.clone(), r2.ctrl.clone()];
    j.push(job("IN", "REF256-valid", true, 0, &rt, &rs)); j.push(job("TX", "REF256-tx1", true, 0, &rt, &rs));
    let mut x = rt.clone(); x.inputs[0].witness[0][200] ^= 1; j.push(job("IN", "REF256-badsig", false, 0, &x, &rs));
    let mut x = rt.clone(); x.outputs[0].value += 1; j.push(job("IN", "REF256-amount", false, 0, &x, &rs));
    let (mut t1, s1) = mk_tx(&[t3.spk.clone()], "h1"); sign320(&t3, &mut t1, &s1);
    j.push(job("IN", "H320-valid", true, 0, &t1, &s1)); j.push(job("TX", "H320-tx1", true, 0, &t1, &s1));
    let mut x = t1.clone(); x.inputs[0].witness[0][1000] ^= 1; j.push(job("IN", "H320-badsig", false, 0, &x, &s1));
    let mut x = t1.clone(); let l = x.outputs[0].script.len(); x.outputs[0].script[l - 1] ^= 1; j.push(job("IN", "H320-recipient", false, 0, &x, &s1));
    let mut x = t1.clone(); x.outputs[0].value -= 1; j.push(job("IN", "H320-amount", false, 0, &x, &s1));
    let mut sp = s1.clone(); sp[0].value -= 1; j.push(job("IN", "H320-spent-amount", false, 0, &t1, &sp));
    let mut x = t1.clone(); let l = x.inputs[0].witness[2].len(); x.inputs[0].witness[2][l - 1] ^= 1; j.push(job("IN", "H320-path-tampered", false, 0, &x, &s1));
    let mut x = t1.clone(); let p32 = x.inputs[0].witness[2][1..33].to_vec(); x.inputs[0].witness[2] = [vec![LEAF_VERSION_320], p32].concat(); j.push(job("IN", "H320-width32-proof", false, 0, &x, &s1));
    let mut x = t1.clone(); x.inputs[0].witness.remove(0); j.push(job("IN", "H320-missing-item", false, 0, &x, &s1));
    let mut x = t1.clone(); x.inputs[0].witness.push(vec![0]); j.push(job("IN", "H320-extra-item", false, 0, &x, &s1));
    let mut sp = s1.clone(); sp[0].script = [vec![OP_3, 0x27], vec![7u8; 39]].concat(); j.push(job("IN", "H320-program39", false, 0, &t1, &sp));
    let lh = leaf_hash_320(0xb4, &t3.leaf); let (mut tv, sv) = mk_tx(&[native_spk_320(&lh)], "hv");
    let sgv = sign_input_320(&t3.sk, &tv, &sv, 0, &t3.leaf).unwrap(); tv.inputs[0].witness = vec![sgv, t3.leaf.clone(), vec![0xb4]]; j.push(job("IN", "H320-unknown-leafver", false, 0, &tv, &sv));
    let lx = [vec![0x01, 0x09, 0x40], vec![7u8; 64], vec![OP_CHECKPQSIG_X]].concat(); let lhx = leaf_hash_320(LEAF_VERSION_320, &lx);
    let (mut tx9, sx9) = mk_tx(&[native_spk_320(&lhx)], "hx"); tx9.inputs[0].witness = vec![vec![0u8; A256.sig_len()], lx, vec![LEAF_VERSION_320]]; j.push(job("IN", "H320-unknown-alg", false, 0, &tx9, &sx9));
    let k128 = keys(AlgId::SlhDsaSha2_128s, "CP6-128s"); let l128 = leaf_script(AlgId::SlhDsaSha2_128s, &k128.pk); let lh128 = leaf_hash_320(LEAF_VERSION_320, &l128);
    let (mut t128, s128) = mk_tx(&[native_spk_320(&lh128)], "h128"); let m128 = auth_message_320(&t128, &s128, 0, &lh128, AlgId::SlhDsaSha2_128s).unwrap();
    let sg128 = pq::sign(AlgId::SlhDsaSha2_128s, &k128.sk, &m128, CTX_320, None).unwrap(); t128.inputs[0].witness = vec![sg128, l128, vec![LEAF_VERSION_320]];
    j.push(job("IN", "H320-valid-128s-forbidden", false, 0, &t128, &s128));
    let r2a = tree256("CP6-H320-A"); let (mut xa, sa) = mk_tx(&[r2a.spk.clone()], "xp1"); let s320 = sign_input_320(&t3.sk, &xa, &sa, 0, &r2a.leaf).unwrap();
    xa.inputs[0].witness = vec![s320, r2a.leaf.clone(), r2a.ctrl.clone()]; j.push(job("IN", "XPROFILE-320sig-in-256tree", false, 0, &xa, &sa));
    let (mut xb, sb) = mk_tx(&[t3.spk.clone()], "xp2"); let s256 = sign_input(A256, &t3.sk, &xb, &sb, 0, &t3.leaf).unwrap();
    xb.inputs[0].witness = vec![s256, t3.leaf.clone(), t3.ctrl.clone()]; j.push(job("IN", "XPROFILE-256sig-in-320tree", false, 0, &xb, &sb));
    let (mut t2, s2) = mk_tx(&[t3.spk.clone(), t3.spk.clone()], "h2"); sign320(&t3, &mut t2, &s2);
    j.push(job("TX", "H320-tx2-both-native", true, 0, &t2, &s2)); j.push(job("IN", "H320-tx2-input1", true, 1, &t2, &s2));
    let mut x = t2.clone(); x.inputs[1].witness = x.inputs[0].witness.clone(); j.push(job("IN", "H320-cross-input-replay", false, 1, &x, &s2));
    let mut x = t2.clone(); x.inputs[1].witness[0][500] ^= 1; j.push(job("TX", "H320-tx2-second-input-bad", false, 0, &x, &s2)); j.push(job("IN", "H320-tx2-first-input-still-ok", true, 0, &x, &s2));
    let mut sp = s2.clone(); sp[1].value -= 1; j.push(job("IN", "H320-other-spent-amount", false, 0, &t2, &sp));
    let (mut tm, sm) = mk_tx(&[t3.spk.clone(), p2wsh_op1()], "hm"); sign320(&t3, &mut tm, &sm); j.push(job("TX", "H320-mixed-native+p2wsh", true, 0, &tm, &sm));
    let mut x = tm.clone(); x.inputs[1].witness = vec![vec![0x52]]; j.push(job("TX", "H320-mixed-conventional-bad", false, 0, &x, &sm)); j.last_mut().unwrap().rust_expect = true; // native input is valid; P2WSH failure is Core-scope
    // parser corpus (base: H320-tx1 without witness, 1 input / 2 outputs)
    let base = serialize_tx(&{ let mut y = t1.clone(); y.inputs[0].witness.clear(); y }, false); let n = base.len();
    let mut p = vec![PJob { label: "P-valid-segwit", expect: true, bytes: serialize_tx(&t1, true) }, PJob { label: "P-valid-nowitness", expect: true, bytes: base.clone() }];
    p.push(PJob { label: "P-noncanonical-outcount", expect: false, bytes: [&base[..46], &[0xfd, 0x02, 0x00], &base[47..]].concat() });
    p.push(PJob { label: "P-truncated", expect: false, bytes: base[..n - 3].to_vec() });
    p.push(PJob { label: "P-trailing", expect: false, bytes: [base.clone(), vec![0]].concat() });
    p.push(PJob { label: "P-oversized-script-len", expect: false, bytes: [&base[..55], &[0xfe, 0xff, 0xff, 0xff, 0x0f], &base[56..]].concat() });
    p.push(PJob { label: "P-superfluous-witness", expect: false, bytes: [&base[..4], &[0u8, 1], &base[4..n - 4], &[0u8], &base[n - 4..]].concat() });
    p.push(PJob { label: "P-unknown-flag", expect: false, bytes: [&base[..4], &[0u8, 2], &base[4..]].concat() });
    p.push(PJob { label: "P-witness-overflow", expect: false, bytes: [&base[..4], &[0u8, 1], &base[4..n - 4], &[5u8, 1, 0xaa], &base[n - 4..]].concat() });
    (j, p)
}
fn rust_verdict(jb: &Job) -> (bool, String) {
    match jb.kind { "TX" => { let r = verify_tx(&en(), &jb.tx, &jb.spent); (r.is_ok(), format!("{:?}", r)) }, _ => { let r = verify_input_any(&en(), &jb.tx, &jb.spent, jb.n); (r.is_ok(), format!("{:?}", r)) } }
}
pub fn write_fixtures(dir: &str) {
    let (jobs, pj) = build_jobs(); let mut out = String::new();
    for jb in &jobs { let (rv, _) = rust_verdict(jb); out += &format!("{} {} {} {} {} {} {}\n", jb.kind, jb.label, jb.expect as u8, jb.n, hex::encode(serialize_tx(&jb.tx, true)), hex::encode(serialize_spent(&jb.spent)), rv as u8); }
    for p in &pj { out += &format!("PARSE {} {} - {} - {}\n", p.label, p.expect as u8, hex::encode(&p.bytes), parse_tx(&p.bytes).is_ok() as u8); }
    std::fs::write(format!("{}/jobs.txt", dir), out).unwrap(); println!("wrote {} jobs + {} parse cases", jobs.len(), pj.len());
}
pub fn suite6(t: &mut T, acvp_path: &str, cp5_vec: &str) {
    let raw = std::fs::read(acvp_path).expect("acvp"); let sha = hex::encode(Sha256::digest(&raw));
    t.c("A1", "ACVP subset file SHA-256 matches pinned value", sha == ACVP_SUBSET_SHA256, &sha[..16]);
    let js = String::from_utf8(raw).unwrap(); let r = acvp_check(&js);
    t.c("A2", "ACVP complete: groups 19/23/31/33, 4x14 = 56 vectors, 8 accept / 48 reject", r == Ok((8, 48)), &format!("{:?}", r));
    let mut v: serde_json::Value = serde_json::from_str(&js).unwrap();
    let mut v1 = v.clone(); v1["testGroups"].as_array_mut().unwrap().pop(); t.c("A3", "ACVP missing group fails qualification", acvp_check(&v1.to_string()).is_err(), "");
    let mut v2 = v.clone(); v2["testGroups"][0]["tests"] = serde_json::json!([]); t.c("A4", "ACVP empty group fails qualification", acvp_check(&v2.to_string()).is_err(), "");
    t.c("A5", "ACVP malformed JSON fails qualification", acvp_check("{").is_err(), "");
    let f = !v["testGroups"][0]["tests"][0]["testPassed"].as_bool().unwrap(); v["testGroups"][0]["tests"][0]["testPassed"] = serde_json::json!(f);
    t.c("A6", "ACVP flipped expectation fails qualification", acvp_check(&v.to_string()).is_err(), "");
    let (jobs, pj) = build_jobs();
    for jb in &jobs { let (rv, d) = rust_verdict(jb); t.c("J", &format!("Rust {} {} rust_scope_expect={}", jb.kind, jb.label, jb.rust_expect), rv == jb.rust_expect, &d[..d.len().min(60)]); }
    for p in &pj { let r = parse_tx(&p.bytes); t.c("P", &format!("Rust parse {} expect_ok={}", p.label, p.expect), r.is_ok() == p.expect, &format!("{:?}", r.err())); }
    let mk = |pre: &[u8]| -> Vec<u8> { let b = serialize_tx(&{ let (mut y, _) = mk_tx(&[p2wsh_op1()], "c"); y.inputs[0].witness.clear(); y }, false); [&b[..4], pre, &b[5..]].concat() };
    for (id, pre) in [("K1", vec![0xfd, 0x01, 0x00]), ("K2", vec![0xfe, 0x01, 0, 0, 0]), ("K3", vec![0xff, 0x01, 0, 0, 0, 0, 0, 0, 0])] {
        t.c(id, &format!("non-minimal CompactSize {:02x}.. rejected", pre[0]), parse_tx(&mk(&pre)) == Err(NativeError::Parse("non-canonical compactsize")), "");
    }
    t.c("K4", "canonical CompactSize accepted", parse_tx(&mk(&[0x01])).is_ok(), "");
    let t3 = tree320("CP6-H320-A"); let (mut t1, s1) = mk_tx(&[t3.spk.clone()], "h1"); sign320(&t3, &mut t1, &s1);
    t.c("W1", "BQS-320 widths: program 40 B, proof element 40 B, leaf hash 40 B", t3.spk.len() == 42 && t3.ctrl.len() == 41 && leaf_hash_320(LEAF_VERSION_320, &t3.leaf).len() == 40, "");
    let m = auth_message_320(&t1, &s1, 0, &[0u8; 40], A256).unwrap(); t.c("W2", "BQSAM v2 length = 5+1+1+21+1+1+64+4+40 = 138", m.len() == 138, &m.len().to_string());
    t.c("W3", "BQS-320 disabled by default", verify_input_320(&ExpConfig::default(), &t1, &s1, 0) == Err(NativeError::ExperimentalDisabled), "");
    let k128 = keys(AlgId::SlhDsaSha2_128s, "CP6-128s"); let l128 = leaf_script(AlgId::SlhDsaSha2_128s, &k128.pk); let lh128 = leaf_hash_320(LEAF_VERSION_320, &l128);
    let (mut t128, s128) = mk_tx(&[native_spk_320(&lh128)], "h128"); let m128 = auth_message_320(&t128, &s128, 0, &lh128, AlgId::SlhDsaSha2_128s).unwrap();
    let sg = pq::sign(AlgId::SlhDsaSha2_128s, &k128.sk, &m128, CTX_320, None).unwrap();
    t.c("W4", "the 128s signature IS cryptographically valid ...", pq::verify(AlgId::SlhDsaSha2_128s, &k128.pk, &m128, CTX_320, &sg).is_ok(), "");
    t128.inputs[0].witness = vec![sg, l128, vec![LEAF_VERSION_320]];
    t.c("W5", "... yet BQS-320-HIGH rejects it (no weaker path)", verify_input_320(&en(), &t128, &s128, 0) == Err(NativeError::ProfileAlgorithmForbidden(1)), "");
    let txb = serialize_tx(&t1, true); let spb = serialize_spent(&s1); let mut d: u32 = 99;
    // SAFETY (test): valid buffers with exact lengths.
    unsafe {
        t.c("F1", "FFI valid authorization -> 0", bqs_ffi_verify_input(txb.as_ptr(), txb.len(), spb.as_ptr(), spb.len(), 0, &mut d) == 0 && d == 0, "");
        t.c("F2", "FFI null tx pointer -> -1", bqs_ffi_verify_input(std::ptr::null(), 10, spb.as_ptr(), spb.len(), 0, &mut d) == -1, "");
        t.c("F3", "FFI null spent pointer -> -1", bqs_ffi_verify_input(txb.as_ptr(), txb.len(), std::ptr::null(), 0, 0, &mut d) == -1, "");
        t.c("F4", "FFI zero / oversized length -> -2 (no read)", bqs_ffi_verify_input(txb.as_ptr(), 0, spb.as_ptr(), spb.len(), 0, &mut d) == -2 && bqs_ffi_verify_input(txb.as_ptr(), MAX_TX_BYTES + 1, spb.as_ptr(), spb.len(), 0, &mut d) == -2, "");
        let g = [1u8, 2, 3]; t.c("F5", "FFI garbage tx -> -3", bqs_ffi_verify_input(g.as_ptr(), 3, spb.as_ptr(), spb.len(), 0, &mut d) == -3, "");
        t.c("F6", "FFI garbage spent -> -4", bqs_ffi_verify_input(txb.as_ptr(), txb.len(), g.as_ptr(), 3, 0, &mut d) == -4, "");
        let mut bad = t1.clone(); bad.inputs[0].witness[0][7] ^= 1; let bb = serialize_tx(&bad, true);
        t.c("F7", "FFI invalid signature -> 1, detail 15", bqs_ffi_verify_input(bb.as_ptr(), bb.len(), spb.as_ptr(), spb.len(), 0, &mut d) == 1 && d == 15, &d.to_string());
        t.c("F8", "FFI null detail pointer tolerated", bqs_ffi_verify_input(txb.as_ptr(), txb.len(), spb.as_ptr(), spb.len(), 0, std::ptr::null_mut()) == 0, "");
        t.c("F9", "FFI input index out of range -> 1, detail 3", bqs_ffi_verify_input(txb.as_ptr(), txb.len(), spb.as_ptr(), spb.len(), 9, &mut d) == 1 && d == 3, "");
    }
    for alg in ["SLH-DSA-SHA2-128s", "SLH-DSA-SHA2-256s"] {
        let tx = parse_tx(&hex::decode(std::fs::read_to_string(format!("{}/{}-honest.tx.hex", cp5_vec, alg)).unwrap().trim()).unwrap()).unwrap();
        let sp: Vec<TxOut> = serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(format!("{}/{}-spent.json", cp5_vec, alg)).unwrap()).unwrap()
            .as_array().unwrap().iter().map(|o| TxOut { value: o["value"].as_u64().unwrap(), script: hex::decode(o["script"].as_str().unwrap()).unwrap() }).collect();
        t.c("H1", &format!("CP5 historical vector {} still VALID under frozen BQS-256-REFERENCE (v1)", alg), verify_input(&en(), &tx, &sp, 0).is_ok(), "");
    }
    let q = |n: f64, lt: f64| (n - lt) / 2.0;
    let row: Vec<f64> = [0.0, 10.0, 20.0, 30.0, 40.0].iter().map(|&l| q(320.0, l)).collect();
    t.c("M1", "Q_commitment(320, T=2^0..2^40) = 160,155,150,145,140", row == vec![160.0, 155.0, 150.0, 145.0, 140.0], &format!("{:?}", row));
    for n in [256.0, 288.0, 320.0, 384.0, 512.0] { println!("  MODEL n={} Q(T=1,2^10,2^20,2^30,2^40) = {:?}", n, [0.0, 10.0, 20.0, 30.0, 40.0].iter().map(|&l| q(n, l)).collect::<Vec<_>>()); }
    let _ = PqError::VerificationFailed;
}
fn st(v: &mut Vec<f64>) -> (f64, f64) { v.sort_by(|a, b| a.partial_cmp(b).unwrap()); let p = v[(((v.len() as f64) * 0.95).ceil() as usize).max(1).min(v.len()) - 1]; (v[v.len() / 2], p) }
fn ms(t0: Instant) -> f64 { t0.elapsed().as_secs_f64() * 1e3 }
pub fn bench6() {
    println!("BENCH6 env: single thread, release; varied messages (distinct locktimes => distinct BQSAM messages and signatures)");
    let t3 = tree320("CP6-H320-A"); let r2 = tree256("CP6-REF-A"); let cfg = en();
    for prof in ["BQS-256-REFERENCE", "BQS-320-HIGH"] {
        let (mut ver, mut sg, mut bad, mut mal, mut prep) = (vec![], vec![], vec![], vec![], vec![]);
        for i in 0..6u32 {
            let spk = if prof == "BQS-320-HIGH" { t3.spk.clone() } else { r2.spk.clone() };
            let (mut tx, sp) = mk_tx(&[spk], &format!("bench-{}-{}", prof, i)); tx.locktime = i; let t0 = Instant::now();
            if prof == "BQS-320-HIGH" { sign320(&t3, &mut tx, &sp) } else { let s = sign_input(A256, &r2.sk, &tx, &sp, 0, &r2.leaf).unwrap(); tx.inputs[0].witness = vec![s, r2.leaf.clone(), r2.ctrl.clone()]; }
            sg.push(ms(t0));
            for _ in 0..5 { let t0 = Instant::now(); verify_input_any(&cfg, &tx, &sp, 0).unwrap(); ver.push(ms(t0)); }
            let mut x = tx.clone(); x.inputs[0].witness[0][(i as usize * 4111) % A256.sig_len()] ^= 1;
            for _ in 0..3 { let t0 = Instant::now(); assert!(verify_input_any(&cfg, &x, &sp, 0).is_err()); bad.push(ms(t0)); }
            let mut y = tx.clone(); y.inputs[0].witness[0].pop();
            for _ in 0..20 { let t0 = Instant::now(); assert!(verify_input_any(&cfg, &y, &sp, 0).is_err()); mal.push(ms(t0)); }
            for _ in 0..20 { let t0 = Instant::now(); if prof == "BQS-320-HIGH" { let _ = auth_message_320(&tx, &sp, 0, &[0u8; 40], A256).unwrap(); } else { let _ = auth_message(&tx, &sp, 0, &[0u8; 32], A256).unwrap(); } prep.push(ms(t0) * 1e3); }
        }
        let (a, b) = st(&mut sg); let (c, d) = st(&mut ver); let (e, f) = st(&mut bad); let (g, hh) = st(&mut mal); let (k, l) = st(&mut prep);
        println!("BENCH6 {} sign_ms med={:.1} p95={:.1} (n=6) | verify_valid_ms med={:.3} p95={:.3} (n=30, 6 distinct msgs) | verify_invalid_sig_ms med={:.3} p95={:.3} (n=18) | malformed_len_ms med={:.4} p95={:.4} (n=120) | msg_prep_us med={:.2} p95={:.2}",
                 prof, a, b, c, d, e, f, g, hh, k, l);
    }
    for depth in [0usize, 8, 32] {
        let path320: Vec<[u8; 40]> = (0..depth).map(|i| { let mut a = [0u8; 40]; a[0] = i as u8; a }).collect(); let path256: Vec<[u8; 32]> = (0..depth).map(|i| { let mut a = [0u8; 32]; a[0] = i as u8; a }).collect();
        let t0 = Instant::now(); for _ in 0..2000 { let mut c = leaf_hash_320(LEAF_VERSION_320, &t3.leaf); for p in &path320 { c = branch_320(&c, p); } std::hint::black_box(c); } let a = ms(t0) / 2000.0 * 1e3;
        let t0 = Instant::now(); for _ in 0..2000 { let mut c = leaf_hash(LEAF_VERSION_PQ, &r2.leaf); for p in &path256 { c = branch(&c, p); } std::hint::black_box(c); } let b = ms(t0) / 2000.0 * 1e3;
        println!("BENCH6 merkle depth={} verify_us: 320-profile={:.2} 256-profile={:.2}", depth, a, b);
    }
    for k in [1usize, 2, 4, 8, 16] {
        let (mut tx, sp) = mk_tx(&vec![t3.spk.clone(); k], &format!("scale{}", k)); let t0 = Instant::now(); sign320(&t3, &mut tx, &sp); let s = ms(t0);
        let t0 = Instant::now(); verify_tx(&cfg, &tx, &sp).unwrap(); let v = ms(t0);
        let t0 = Instant::now(); for i in 0..k { std::hint::black_box(auth_message_320(&tx, &sp, i, &[0u8; 40], A256).unwrap()); } let p2 = ms(t0) * 1e3;
        let t0 = Instant::now(); let c = txctx_hash_320(&tx, &sp).unwrap(); for i in 0..k { std::hint::black_box(auth_message_320_with_ctx(&c, i, &[0u8; 40], A256)); } let pc = ms(t0) * 1e3;
        let mut v1b = 0; let t0 = Instant::now(); for i in 0..k { v1b += auth_message(&tx, &sp, i, &[0u8; 32], A256).unwrap().len(); } let p1 = ms(t0) * 1e3;
        let (bs, ts, w, vs) = weight(&tx); let ctxb: usize = sp.iter().map(|o| 12 + o.script.len()).sum();
        println!("BENCH6 scale k={:>2} inputs: sign_total_ms={:.0} verify_tx_ms={:.2} ({:.3}/input) | prep_us v2_recompute={:.1} v2_cached_ctx={:.1} v1_full={:.1} (v1 bytes hashed by SLH-DSA={}) | base={} total={} weight={} vsize={} spent_ctx_bytes_not_in_weight={}",
                 k, s, v, v / k as f64, p2, pc, p1, v1b, bs, ts, w, vs, ctxb);
    }
    use k256::schnorr::{signature::{Signer, Verifier}, SigningKey};
    let sk = SigningKey::from_bytes(&k256::FieldBytes::from(h("BQS-CP6-synthetic-schnorr"))).unwrap(); let vk = *sk.verifying_key(); let mut vf = vec![];
    for i in 0..500u32 { let m = h(&format!("m{}", i)); let s: k256::schnorr::Signature = sk.sign(&m); let t0 = Instant::now(); vk.verify(&m, &s).unwrap(); vf.push(ms(t0)); }
    let (e, g) = st(&mut vf); println!("BENCH6 BIP340-Schnorr(k256) varied-msg verify_ms med={:.4} p95={:.4} (n=500)", e, g);
    if let Ok(s) = std::fs::read_to_string("/proc/self/status") { for l in s.lines() { if l.starts_with("VmHWM") { println!("BENCH6 {}", l.replace('\t', " ")); } } }
}

// CP8A: child module so the CP8A suite reuses the CP6 synthetic builders unchanged.
#[path = "cp8a.rs"]
pub mod cp8a;
// CP8B: Level-4 synthetic transaction builder and F-71/F-72 binding tests (child module; reuses CP6 builders).
#[path = "cp8b.rs"]
pub mod cp8b;
