//! BQS CP5 suite + bench. SYNTHETIC / NON-PRODUCTION fixtures only. Usage: bqs-native suite <acvp.json> <vector_dir> | bench
use bqs_native::*;
use bqs_pqcrypto::{self as pq, AlgId, PqError};
use sha2::{Digest, Sha256};
use std::time::Instant;
mod cp6;

struct T { pass: u32, fail: u32 }
impl T {
    fn c(&mut self, id: &str, desc: &str, ok: bool, detail: &str) {
        println!("{} {:<7} {:<70} {}", if ok { "PASS" } else { "FAIL" }, id, desc, detail);
        if ok { self.pass += 1 } else { self.fail += 1 }
    }
}
fn h(s: &str) -> [u8; 32] { let mut o = [0u8; 32]; o.copy_from_slice(&Sha256::digest(s.as_bytes())); o }
fn keys(alg: AlgId, label: &str) -> pq::KeyPair {
    let n = alg.n(); let f = |k: &str| h(&format!("BQS-CP5-SYNTHETIC-NONPRODUCTION|{}|{}|{}", alg.name(), label, k));
    let (a, b, c) = (f("sk_seed"), f("sk_prf"), f("pk_seed"));
    pq::keygen_from_seeds(alg, &a[..n], &b[..n], &c[..n]).expect("keygen")
}
fn p2wpkh_like(tag: &str) -> Vec<u8> { let x = h(tag); let mut s = vec![0x00, 0x14]; s.extend_from_slice(&x[..20]); s }
fn is_sig_fail(r: &Result<(), NativeError>) -> bool { matches!(r, Err(NativeError::Crypto(PqError::VerificationFailed))) }

fn acvp(t: &mut T, path: &str) {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).expect("acvp file")).expect("json");
    for g in v["testGroups"].as_array().unwrap() {
        let ps = g["parameterSet"].as_str().unwrap(); let alg = match AlgId::from_name(ps) { Some(a) => a, None => continue };
        let iface = g["signatureInterface"].as_str().unwrap_or(""); let (mut ok, mut n, mut neg) = (0, 0, 0);
        for tc in g["tests"].as_array().unwrap() {
            let d = |k: &str| hex::decode(tc[k].as_str().unwrap_or("")).unwrap();
            let (pk, m, s) = (d("pk"), d("message"), d("signature")); let exp = tc["testPassed"].as_bool().unwrap();
            let r = if iface == "internal" { pq::verify_internal(alg, &pk, &m, &s) } else { pq::verify(alg, &pk, &m, &d("context"), &s) };
            n += 1; if !exp { neg += 1; }
            if r.is_ok() == exp { ok += 1 } else { println!("  ACVP mismatch tg{} tc{} expected={} got={:?} reason={}", g["tgId"], tc["tcId"], exp, r, tc["reason"]); }
        }
        t.c(&format!("ACVP{}", g["tgId"]), &format!("NIST ACVP sigVer {} {} (expected-reject cases {})", ps, iface, neg), ok == n && n > 0, &format!("{}/{}", ok, n));
    }
}

fn crypto(t: &mut T, alg: AlgId) {
    let (ka, kb) = (keys(alg, "A"), keys(alg, "B")); let ctx = pq::BQS_FIPS205_CONTEXT; let msg = b"BQS-CP5 standalone synthetic message";
    let s = pq::sign(alg, &ka.sk, msg, ctx, None).unwrap(); let p = alg.name();
    t.c("C1", &format!("{} sizes pk={} sig={} (expected {} / {})", p, ka.pk.len(), s.len(), alg.pk_len(), alg.sig_len()), ka.pk.len() == alg.pk_len() && s.len() == alg.sig_len(), "");
    t.c("C2", &format!("{} valid signature accepted", p), pq::verify(alg, &ka.pk, msg, ctx, &s).is_ok(), "");
    let mut bad = s.clone(); bad[100] ^= 1;
    t.c("C3", &format!("{} bit-flipped signature rejected", p), pq::verify(alg, &ka.pk, msg, ctx, &bad) == Err(PqError::VerificationFailed), "");
    t.c("C4", &format!("{} wrong public key rejected", p), pq::verify(alg, &kb.pk, msg, ctx, &s) == Err(PqError::VerificationFailed), "");
    t.c("C5", &format!("{} modified message rejected", p), pq::verify(alg, &ka.pk, b"BQS-CP5 standalone synthetic messagE", ctx, &s) == Err(PqError::VerificationFailed), "");
    let r = pq::verify(alg, &ka.pk, msg, ctx, &s[..s.len() - 1]); t.c("C6", &format!("{} truncated signature rejected", p), matches!(r, Err(PqError::BadLength { .. })), &format!("{:?}", r));
    let mut big = s.clone(); big.push(0x01); let r = pq::verify(alg, &ka.pk, msg, ctx, &big);
    t.c("C7", &format!("{} oversized signature (+1 byte) rejected", p), matches!(r, Err(PqError::BadLength { .. })), "");
    t.c("C8", "invalid algorithm identifiers 0x00/0x03/0xff rejected", [0u8, 3, 0xff].iter().all(|b| AlgId::from_byte(*b) == Err(PqError::UnknownAlgorithm(*b))), "");
    t.c("C9", &format!("{} wrong FIPS 205 context rejected (domain separation)", p), pq::verify(alg, &ka.pk, msg, b"OTHER", &s) == Err(PqError::VerificationFailed), "");
    let other = if alg == AlgId::SlhDsaSha2_128s { AlgId::SlhDsaSha2_256s } else { AlgId::SlhDsaSha2_128s };
    t.c("C10", &format!("{} signature presented as {} rejected", p, other.name()), matches!(pq::verify(other, &ka.pk, msg, ctx, &s), Err(PqError::BadLength { .. })), "");
    t.c("C11", &format!("{} malformed public-key length rejected", p), matches!(pq::verify(alg, &ka.pk[1..], msg, ctx, &s), Err(PqError::BadLength { .. })), "");
    t.c("C12", &format!("{} deterministic variant reproducible", p), pq::sign(alg, &ka.sk, msg, ctx, None).unwrap() == s, "");
}

struct Fx { alg: AlgId, kb: pq::KeyPair, leaf_a: Vec<u8>, leaf_b: Vec<u8>, la: [u8; 32], ctrl_a: Vec<u8>, ctrl_b: Vec<u8>, tx: Tx, spent: Vec<TxOut>, sig: Vec<u8>, ka: pq::KeyPair }
fn fixture(alg: AlgId) -> Fx {
    let (ka, kb) = (keys(alg, "A"), keys(alg, "B"));
    let (leaf_a, leaf_b) = (leaf_script(alg, &ka.pk), leaf_script(alg, &kb.pk));
    let (la, lb) = (leaf_hash(LEAF_VERSION_PQ, &leaf_a), leaf_hash(LEAF_VERSION_PQ, &leaf_b));
    let (root, paths) = merkle(&[la, lb]); let spk = native_spk(&root);
    let (ctrl_a, ctrl_b) = (control_block(LEAF_VERSION_PQ, &paths[0]), control_block(LEAF_VERSION_PQ, &paths[1]));
    let spent = vec![TxOut { value: 50_000, script: spk.clone() }, TxOut { value: 60_000, script: spk.clone() }];
    let mut tx = Tx { version: 2, locktime: 0,
        inputs: vec![TxIn { prev_txid: h("BQS-CP5-SYNTHETIC-PREVOUT|0"), prev_vout: 0, script_sig: vec![], sequence: 0xffff_fffd, witness: vec![] },
                     TxIn { prev_txid: h("BQS-CP5-SYNTHETIC-PREVOUT|1"), prev_vout: 1, script_sig: vec![], sequence: 0xffff_fffd, witness: vec![] }],
        outputs: vec![TxOut { value: 80_000, script: p2wpkh_like("BQS-CP5-synthetic-recipient") }, TxOut { value: 29_000, script: spk.clone() }] };
    let sig = sign_input(alg, &ka.sk, &tx, &spent, 0, &leaf_a).unwrap();
    tx.inputs[0].witness = vec![sig.clone(), leaf_a.clone(), ctrl_a.clone()];
    Fx { alg, kb, leaf_a, leaf_b, la, ctrl_a, ctrl_b, tx, spent, sig, ka }
}
fn binding(t: &mut T, alg: AlgId, vec_dir: &str) {
    let f = fixture(alg); let p = alg.name(); let cfg = ExpConfig { enabled: true, ..Default::default() };
    let other_spk = native_spk(&h("BQS-CP5-other-root"));
    t.c("B0", &format!("{} honest spend VALID (integrated verifier)", p), verify_input(&cfg, &f.tx, &f.spent, 0).is_ok(), "");
    let ser = serialize_tx(&f.tx, true); t.c("B0s", "serialization round-trip", parse_tx(&ser).as_ref() == Ok(&f.tx), &format!("{} bytes", ser.len()));
    std::fs::write(format!("{}/{}-honest.tx.hex", vec_dir, p), hex::encode(&ser)).unwrap();
    std::fs::write(format!("{}/{}-spent.json", vec_dir, p), serde_json::json!(f.spent.iter().map(|o| serde_json::json!({"value": o.value, "script": hex::encode(&o.script)})).collect::<Vec<_>>()).to_string()).unwrap();
    t.c("P6", &format!("{} experimental mode DISABLED by default", p), verify_input(&ExpConfig::default(), &f.tx, &f.spent, 0) == Err(NativeError::ExperimentalDisabled), "");
    let muts: [(&str, &str); 14] = [("B1", "recipient script changed"), ("B2", "output amount -1 sat"), ("B3", "own input outpoint txid changed"), ("B4", "own input vout changed"),
        ("B5", "prevout amount changed"), ("B6", "other input's prevout script changed"), ("B7", "locktime changed"), ("B8", "own input sequence changed"),
        ("B9", "other input sequence changed"), ("B10", "output added"), ("B11", "output removed"), ("B12", "outputs reordered"), ("B13", "tx version changed"), ("B14", "other input outpoint changed")];
    for (k, (id, d)) in muts.iter().enumerate() {
        let (mut tx, mut sp) = (f.tx.clone(), f.spent.clone());
        match k { 0 => { let l = tx.outputs[0].script.len(); tx.outputs[0].script[l - 1] ^= 1 }, 1 => tx.outputs[0].value -= 1, 2 => tx.inputs[0].prev_txid[0] ^= 1,
            3 => tx.inputs[0].prev_vout += 1, 4 => sp[0].value -= 1, 5 => sp[1].script = other_spk.clone(), 6 => tx.locktime += 1, 7 => tx.inputs[0].sequence -= 1,
            8 => tx.inputs[1].sequence -= 1, 9 => tx.outputs.push(TxOut { value: 1, script: p2wpkh_like("attacker") }), 10 => { tx.outputs.pop(); },
            11 => tx.outputs.swap(0, 1), 12 => tx.version = 3, _ => tx.inputs[1].prev_txid[5] ^= 1 }
        let r = verify_input(&cfg, &tx, &sp, 0); t.c(id, &format!("{} {} -> rejected by PQ signature", p, d), is_sig_fail(&r), &format!("{:?}", r));
    }
    let mut sp = f.spent.clone(); sp[0].script = other_spk.clone(); let r = verify_input(&cfg, &f.tx, &sp, 0);
    t.c("B15", &format!("{} own prevout script changed -> commitment mismatch", p), r == Err(NativeError::CommitmentMismatch), "");
    let mut msg = auth_message(&f.tx, &f.spent, 0, &f.la, alg).unwrap(); let mut sp2 = f.spent.clone(); sp2[0].script = other_spk.clone();
    let m2 = auth_message(&f.tx, &sp2, 0, &f.la, alg).unwrap();
    t.c("B16", &format!("{} message-level: own prevout script bound by signature", p), pq::verify(alg, &f.ka.pk, &m2, pq::BQS_FIPS205_CONTEXT, &f.sig) == Err(PqError::VerificationFailed), "");
    let mut tx = f.tx.clone(); tx.inputs[1].witness = tx.inputs[0].witness.clone(); let r = verify_input(&cfg, &tx, &f.spent, 1);
    t.c("B17", &format!("{} cross-input replay (input0 witness on input1) rejected", p), is_sig_fail(&r), &format!("{:?}", r));
    t.c("D1", &format!("{} wrong FIPS 205 context rejected", p), pq::verify(alg, &f.ka.pk, &msg, b"OTHER-CTX", &f.sig) == Err(PqError::VerificationFailed), "");
    t.c("D2", &format!("{} empty context (plain FIPS 205) rejected", p), pq::verify(alg, &f.ka.pk, &msg, b"", &f.sig) == Err(PqError::VerificationFailed), "");
    let dm = { let mut m = msg.clone(); m[7] ^= 1; m }; t.c("D3", &format!("{} altered protocol domain rejected", p), pq::verify(alg, &f.ka.pk, &dm, pq::BQS_FIPS205_CONTEXT, &f.sig).is_err(), "");
    let am = { let mut m = msg.clone(); m[7 + DOMAIN.len()] ^= 3; m }; t.c("D4", &format!("{} algorithm-id substitution in message rejected", p), pq::verify(alg, &f.ka.pk, &am, pq::BQS_FIPS205_CONTEXT, &f.sig).is_err(), "");
    let raw = serialize_tx(&{ let mut x = f.tx.clone(); x.inputs[0].witness.clear(); x }, false);
    t.c("D5", &format!("{} cross-protocol: raw tx bytes as message rejected", p), pq::verify(alg, &f.ka.pk, &raw, pq::BQS_FIPS205_CONTEXT, &f.sig).is_err(), "");
    msg.truncate(msg.len() - 1); t.c("D6", &format!("{} truncated message rejected", p), pq::verify(alg, &f.ka.pk, &msg, pq::BQS_FIPS205_CONTEXT, &f.sig).is_err(), "");
    let mut tx = f.tx.clone(); tx.inputs[0].witness = vec![f.sig.clone(), f.leaf_b.clone(), f.ctrl_b.clone()]; let r = verify_input(&cfg, &tx, &f.spent, 0);
    t.c("L1", &format!("{} signature for leaf A presented with leaf B -> rejected", p), is_sig_fail(&r), &format!("{:?}", r));
    let mut tx = f.tx.clone(); let l = tx.inputs[0].witness[2].len(); tx.inputs[0].witness[2][l - 1] ^= 1;
    t.c("L2", &format!("{} tampered Merkle path -> commitment mismatch", p), verify_input(&cfg, &tx, &f.spent, 0) == Err(NativeError::CommitmentMismatch), "");
    // policy
    let w = |items: Vec<Vec<u8>>| { let mut x = f.tx.clone(); x.inputs[0].witness = items; x };
    t.c("P1", "missing signature rejected", verify_input(&cfg, &w(vec![f.leaf_a.clone(), f.ctrl_a.clone()]), &f.spent, 0) == Err(NativeError::WitnessItemCount(2)), "");
    t.c("P2", "empty witness rejected", verify_input(&cfg, &w(vec![]), &f.spent, 0) == Err(NativeError::WitnessItemCount(0)), "");
    t.c("P7", "key-path-style single-item witness rejected (no key path exists)", verify_input(&cfg, &w(vec![f.sig.clone()]), &f.spent, 0) == Err(NativeError::WitnessItemCount(1)), "");
    t.c("P8", "extra (annex-like) 4th witness item rejected", verify_input(&cfg, &w(vec![f.sig.clone(), f.leaf_a.clone(), f.ctrl_a.clone(), vec![0x50]]), &f.spent, 0) == Err(NativeError::WitnessItemCount(4)), "");
    let commit_single = |leaf: &[u8], ver: u8| -> (Vec<TxOut>, Vec<u8>) { let lh = leaf_hash(ver, leaf); let mut sp = f.spent.clone(); sp[0].script = native_spk(&lh); (sp, vec![ver]) };
    let mut lx = vec![0x01, 0x09, 0x20]; lx.extend_from_slice(&[7u8; 32]); lx.push(OP_CHECKPQSIG_X); let (spx, cx) = commit_single(&lx, LEAF_VERSION_PQ);
    let r = verify_input(&cfg, &w(vec![f.sig.clone(), lx.clone(), cx]), &spx, 0); t.c("P3", "committed leaf with unknown algorithm 0x09 rejected (fail-closed)", r == Err(NativeError::Crypto(PqError::UnknownAlgorithm(9))), &format!("{:?}", r));
    let mut s2 = f.sig.clone(); s2.push(0x01); let r = verify_input(&cfg, &w(vec![s2, f.leaf_a.clone(), f.ctrl_a.clone()]), &f.spent, 0);
    t.c("P4a", "signature with appended hashtype-like byte rejected", matches!(r, Err(NativeError::Crypto(PqError::BadLength { .. }))), "");
    let mut lnm = vec![0x01, alg.to_byte(), 0x4c, alg.pk_len() as u8]; lnm.extend_from_slice(&f.ka.pk); lnm.push(OP_CHECKPQSIG_X); let (spn, cn) = commit_single(&lnm, LEAF_VERSION_PQ);
    t.c("P4b", "committed leaf with non-minimal pk push rejected", verify_input(&cfg, &w(vec![f.sig.clone(), lnm.clone(), cn]), &spn, 0) == Err(NativeError::LeafTemplateInvalid), "");
    let (spv, cv) = commit_single(&f.leaf_a, 0xb2); t.c("P5", "committed unknown leaf version 0xb2 rejected (no OP_SUCCESS semantics)", verify_input(&cfg, &w(vec![f.sig.clone(), f.leaf_a.clone(), cv]), &spv, 0) == Err(NativeError::UnknownLeafVersion(0xb2)), "");
    let mut ls = f.leaf_a.clone(); let n = ls.len(); ls[n - 1] = 0x51; let (sps, cs) = commit_single(&ls, LEAF_VERSION_PQ);
    t.c("P9", "committed leaf ending OP_1 (would 'succeed' in Script) rejected", verify_input(&cfg, &w(vec![f.sig.clone(), ls.clone(), cs]), &sps, 0) == Err(NativeError::LeafTemplateInvalid), "");
    let mut x = f.tx.clone(); x.inputs[0].script_sig = vec![0x51]; t.c("P10", "non-empty scriptSig on native input rejected", verify_input(&cfg, &x, &f.spent, 0) == Err(NativeError::ScriptSigNotEmpty), "");
    let mut sp = f.spent.clone(); sp[0].script = p2wpkh_like("x"); t.c("P11", "non-native prevout not handled by experimental rule", verify_input(&cfg, &f.tx, &sp, 0) == Err(NativeError::NotNativeOutput), "");
    // resource / malformed
    t.c("R1", "witness total above per-input budget rejected before verification", matches!(verify_input(&cfg, &w(vec![vec![0u8; 40_000], f.leaf_a.clone(), f.ctrl_a.clone()]), &f.spent, 0), Err(NativeError::WitnessTooLarge(_))), "");
    let mut deep = vec![LEAF_VERSION_PQ]; deep.extend(std::iter::repeat(0u8).take(33 * 32));
    t.c("R2", "control path depth 33 (> 32) rejected", verify_input(&cfg, &w(vec![f.sig.clone(), f.leaf_a.clone(), deep]), &f.spent, 0) == Err(NativeError::PathTooDeep(33)), "");
    t.c("R3", "malformed control block length rejected", verify_input(&cfg, &w(vec![f.sig.clone(), f.leaf_a.clone(), vec![LEAF_VERSION_PQ; 34]]), &f.spent, 0) == Err(NativeError::ControlBlockMalformed), "");
    t.c("R4", "truncated transaction bytes -> parse error, no panic", parse_tx(&ser[..ser.len() - 10]).is_err(), "");
    let mut huge = vec![2, 0, 0, 0, 0xff]; huge.extend_from_slice(&[0xff; 8]); t.c("R5", "declared 2^64-1 inputs -> bounded rejection, no allocation", parse_tx(&huge) == Err(NativeError::Parse("count exceeds remaining bytes")), "");
    let mut tr = ser.clone(); tr.push(0); t.c("R6", "trailing bytes rejected", parse_tx(&tr) == Err(NativeError::Parse("trailing bytes")), "");
    let _ = (&f.kb, f.alg);
}
fn stats(v: &mut Vec<f64>) -> (f64, f64) {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap()); let p95 = v[(((v.len() as f64) * 0.95).ceil() as usize).max(1).min(v.len()) - 1]; (v[v.len() / 2], p95)
}
fn bench() {
    println!("BENCH env: single thread, release build, synthetic keys; n small => p95 is coarse");
    for (alg, nk, ns, nv) in [(AlgId::SlhDsaSha2_128s, 5usize, 8usize, 100usize), (AlgId::SlhDsaSha2_256s, 5, 5, 60)] {
        let mut kg = vec![]; let mut kps = vec![];
        for i in 0..nk { let t0 = Instant::now(); kps.push(keys(alg, &format!("bench{}", i))); kg.push(t0.elapsed().as_secs_f64() * 1e3); }
        let msg = vec![0x42u8; 420]; let ctx = pq::BQS_FIPS205_CONTEXT; let mut sg = vec![]; let mut sig = vec![];
        for i in 0..ns { let t0 = Instant::now(); sig = pq::sign(alg, &kps[i % nk].sk, &msg, ctx, None).unwrap(); sg.push(t0.elapsed().as_secs_f64() * 1e3); }
        let pk = &kps[(ns - 1) % nk].pk; let mut vf = vec![];
        for _ in 0..nv { let t0 = Instant::now(); pq::verify(alg, pk, &msg, ctx, &sig).unwrap(); vf.push(t0.elapsed().as_secs_f64() * 1e3); }
        let (a, b) = stats(&mut kg); let (c, d) = stats(&mut sg); let (e, g) = stats(&mut vf);
        println!("BENCH {} pk={}B sig={}B keygen_ms med={:.2} p95={:.2} (n={}) sign_ms med={:.1} p95={:.1} (n={}) verify_ms med={:.3} p95={:.3} (n={}) verify_per_s={:.0}",
                 alg.name(), alg.pk_len(), alg.sig_len(), a, b, nk, c, d, ns, e, g, nv, 1000.0 / e);
        let leaf = leaf_script(alg, pk);
        for (label, ctrl) in [("1-leaf", vec![LEAF_VERSION_PQ]), ("2-leaf", { let mut c = vec![LEAF_VERSION_PQ]; c.extend_from_slice(&[0u8; 32]); c })] {
            let tx = Tx { version: 2, locktime: 0, inputs: vec![TxIn { prev_txid: [1; 32], prev_vout: 0, script_sig: vec![], sequence: 0xffff_fffd, witness: vec![vec![0u8; alg.sig_len()], leaf.clone(), ctrl] }],
                          outputs: vec![TxOut { value: 1000, script: p2wpkh_like("r") }] };
            let (bs, ts, w, vs) = weight(&tx);
            println!("BENCH {} tx 1-in/1-out {}: base={}B total={}B weight={}WU vsize={}vB witness_item_bytes={} fee_sat@1/10/50 sat/vB = {}/{}/{}",
                     alg.name(), label, bs, ts, w, vs, tx.inputs[0].witness.iter().map(|x| x.len()).sum::<usize>(), vs, vs * 10, vs * 50);
        }
    }
    use k256::schnorr::{signature::{Signer, Verifier}, SigningKey};
    let sk = SigningKey::from_bytes(&k256::FieldBytes::from(h("BQS-CP5-synthetic-schnorr"))).unwrap(); let vk = *sk.verifying_key(); let m = [0x42u8; 32];
    let s: k256::schnorr::Signature = sk.sign(&m); let mut vf = vec![];
    for _ in 0..500 { let t0 = Instant::now(); vk.verify(&m, &s).unwrap(); vf.push(t0.elapsed().as_secs_f64() * 1e3); }
    let (e, g) = stats(&mut vf); println!("BENCH BIP340-Schnorr(k256, pure Rust) verify_ms med={:.4} p95={:.4} (n=500) sig=64B pk=32B", e, g);
    if let Ok(st) = std::fs::read_to_string("/proc/self/status") { for l in st.lines() { if l.starts_with("VmHWM") || l.starts_with("VmPeak") { println!("BENCH {}", l.replace('\t', " ")); } } }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(|s| s.as_str()) {
        Some("suite") if a.len() == 4 => {
            let mut t = T { pass: 0, fail: 0 }; acvp(&mut t, &a[2]);
            for alg in [AlgId::SlhDsaSha2_128s, AlgId::SlhDsaSha2_256s] { crypto(&mut t, alg); binding(&mut t, alg, &a[3]); }
            println!("SUMMARY pass={} fail={}", t.pass, t.fail); std::process::exit(if t.fail == 0 { 0 } else { 1 });
        }
        Some("bench") => bench(),
        Some("suite6") if a.len() == 4 => {
            let mut t = T { pass: 0, fail: 0 }; cp6::suite6(&mut t, &a[2], &a[3]);
            println!("SUMMARY pass={} fail={}", t.pass, t.fail); std::process::exit(if t.fail == 0 { 0 } else { 1 });
        }
        Some("fixtures") if a.len() == 3 => cp6::write_fixtures(&a[2]),
        Some("bench6") => cp6::bench6(),
        Some("cp8a") if a.len() == 3 => cp6::cp8a::run(&a[2]),
        Some("l4") if a.len() >= 3 => cp6::cp8b::l4(&a[2..]),
        Some("cp8b") => cp6::cp8b::suite_main(),
        _ => { eprintln!("usage: bqs-native suite <acvp.json> <vector_dir> | bench"); std::process::exit(2); }
    }
}
