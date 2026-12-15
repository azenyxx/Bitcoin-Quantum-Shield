//! BQS-001 CP8B — Level-4 SYNTHETIC transaction builder for the isolated experimental regtest node, and F-71/F-72
//! context-binding tests. Keys are label-derived synthetic research keys; never use for real funds.
use super::*;
use bqs_native::counters;
use bqs_native::ctx::*;

const A128: AlgId = AlgId::SlhDsaSha2_128s;
struct Signer { kind: u8, sk: Vec<u8>, leaf: Vec<u8>, ctrl: Vec<u8>, spk: Vec<u8>, lh: [u8; 40] }
fn signer(name: &str) -> Option<Signer> {
    match name {
        "320A" | "320B" => { let t = tree320(if name == "320A" { "CP8B-L4-A" } else { "CP8B-L4-B" }); let lh = leaf_hash_320(LEAF_VERSION_320, &t.leaf); Some(Signer { kind: 1, sk: t.sk, leaf: t.leaf, ctrl: t.ctrl, spk: t.spk, lh }) }
        "256R" => { let t = tree256("CP8B-L4-R"); Some(Signer { kind: 2, sk: t.sk, leaf: t.leaf, ctrl: t.ctrl, spk: t.spk, lh: [0u8; 40] }) }
        "128s" => { let k = keys(A128, "CP8B-L4-W"); let leaf = leaf_script(A128, &k.pk); let lh = leaf_hash_320(LEAF_VERSION_320, &leaf); Some(Signer { kind: 3, sk: k.sk, leaf, ctrl: vec![LEAF_VERSION_320], spk: native_spk_320(&lh), lh }) }
        "unk" => { let mut leaf = vec![0x01, 0x7f, 32]; leaf.extend_from_slice(&[0x55u8; 32]); leaf.push(OP_CHECKPQSIG_X); let lh = leaf_hash_320(LEAF_VERSION_320, &leaf); Some(Signer { kind: 4, sk: vec![], leaf, ctrl: vec![LEAF_VERSION_320], spk: native_spk_320(&lh), lh }) }
        _ => None,
    }
}
fn unhex(s: &str) -> Vec<u8> { hex::decode(s).expect("hex") }
pub fn l4(a: &[String]) {
    match a.first().map(|s| s.as_str()) {
        Some("spks") => { for n in ["320A", "320B", "256R", "128s", "unk"] { println!("{} {}", n, hex::encode(signer(n).unwrap().spk)); } println!("wsh_true {}", hex::encode(p2wsh_op1())); }
        Some("build") if a.len() == 2 => build(&std::fs::read_to_string(&a[1]).expect("spec")),
        _ => { eprintln!("usage: l4 spks | l4 build <spec>"); std::process::exit(2) }
    }
}
/// Spec lines: `in <txid_display_hex> <vout> <value> <spk_hex> <signer>` | `out <value_u64> <spk_hex>` | `mut <op> <args..>` | `signspent <i> <value>`.
/// Signers: 320A 320B 256R 128s unk (native), wsh_true (P2WSH(OP_TRUE)), p2shv3:<redeem_hex> (garbage witness), none.
fn build(spec: &str) {
    let mut tx = Tx { version: 2, locktime: 0, inputs: vec![], outputs: vec![] };
    let (mut spent, mut sg, mut muts, mut sspent): (Vec<TxOut>, Vec<String>, Vec<Vec<String>>, Vec<(usize, u64)>) = (vec![], vec![], vec![], vec![]);
    for line in spec.lines() {
        let f: Vec<&str> = line.split_whitespace().collect(); if f.is_empty() { continue; }
        match f[0] {
            "in" => { let mut t = unhex(f[1]); t.reverse(); let mut p = [0u8; 32]; p.copy_from_slice(&t);
                tx.inputs.push(TxIn { prev_txid: p, prev_vout: f[2].parse().unwrap(), script_sig: vec![], sequence: 0xffff_fffd, witness: vec![] });
                spent.push(TxOut { value: f[3].parse().unwrap(), script: unhex(f[4]) }); sg.push(f[5].to_string()); }
            "out" => tx.outputs.push(TxOut { value: f[1].parse().unwrap(), script: unhex(f[2]) }),
            "mut" => muts.push(f[1..].iter().map(|x| x.to_string()).collect()),
            "signspent" => sspent.push((f[1].parse().unwrap(), f[2].parse().unwrap())),
            _ => panic!("bad spec line: {}", line),
        }
    }
    let mut ssp = spent.clone(); for (i, v) in &sspent { ssp[*i].value = *v; }
    for i in 0..tx.inputs.len() {
        if sg[i] == "wsh_true" { tx.inputs[i].witness = vec![vec![0x51]]; }
        else if let Some(r) = sg[i].strip_prefix("p2shv3:") { let r = unhex(r); let mut ss = vec![r.len() as u8]; ss.extend_from_slice(&r); tx.inputs[i].script_sig = ss; tx.inputs[i].witness = vec![vec![0x00]]; }
    }
    let mut sigs = vec![];
    for i in 0..tx.inputs.len() { if let Some(k) = signer(&sg[i]) {
        let w = match k.kind {
            1 => vec![sign_input_320(&k.sk, &tx, &ssp, i, &k.leaf).unwrap(), k.leaf.clone(), k.ctrl.clone()],
            2 => vec![sign_input(AlgId::SlhDsaSha2_256s, &k.sk, &tx, &ssp, i, &k.leaf).unwrap(), k.leaf.clone(), k.ctrl.clone()],
            3 => { let m = auth_message_320(&tx, &ssp, i, &k.lh, A128).unwrap(); vec![pq::sign(A128, &k.sk, &m, CTX_320, None).unwrap(), k.leaf.clone(), k.ctrl.clone()] }
            _ => vec![vec![0u8; 29_792], k.leaf.clone(), k.ctrl.clone()],
        }; sigs.push((i, w)); } }
    for (i, w) in sigs { tx.inputs[i].witness = w; }
    for m in &muts {
        let n = |j: usize| -> usize { m[j].parse().unwrap() };
        match m[0].as_str() {
            "flip_sig" => { let w = &mut tx.inputs[n(1)].witness[0]; let l = w.len(); w[l - 1] ^= 1; }
            "swap_sig" => { let (x, y) = (n(1), n(2)); let a = tx.inputs[x].witness[0].clone(); tx.inputs[x].witness[0] = tx.inputs[y].witness[0].clone(); tx.inputs[y].witness[0] = a; }
            "out_value" => { let k = n(1); tx.outputs[k].value = m[2].parse().unwrap(); }
            "out_spk_flip" => { let o = &mut tx.outputs[n(1)].script; let l = o.len(); o[l - 1] ^= 1; }
            "bad_ctrl" => tx.inputs[n(1)].witness[2].push(0x00),
            _ => panic!("bad mut"),
        }
    }
    let raw = serialize_tx(&tx, true); println!("{}", hex::encode(&raw));
    match TxAuthContext::new(&raw, &serialize_spent(&spent), 1) {
        Ok(c) => for i in 0..tx.inputs.len() { if spent[i].script.first() == Some(&OP_3) { eprintln!("RUSTVERIFY in={} code={}", i, match c.verify_input(None, i) { Ok(()) => 0, Err(e) => e.code() }); } },
        Err(e) => eprintln!("RUSTVERIFY ctx_error={}", e.code()),
    }
}
pub fn suite_main() {
    let (mut p, mut f) = (0u32, 0u32);
    let mut ck = |n: &str, ok: bool, d: String| { if ok { p += 1 } else { f += 1 } println!("{} {} {}", if ok { "PASS" } else { "FAIL" }, n, d); };
    let code = |r: Result<(), CtxError>| match r { Ok(()) => 0, Err(e) => e.code() };
    let t = tree320("CP8B-F71"); let (mut tx, sp) = mk_tx(&[t.spk.clone(), t.spk.clone()], "cp8b-f71"); sign320(&t, &mut tx, &sp);
    let raw = serialize_tx(&tx, true); let sb = serialize_spent(&sp); let c = TxAuthContext::new(&raw, &sb, 1).unwrap(); let w = *c.wtxid();
    let (v0, v1) = (sp[0].value as i64, sp[1].value as i64);
    ck("F71-01 bound verification accepts both correctly identified inputs", code(c.verify_input_bound(&w, 1, 0, v0, &sp[0].script)) == 0 && code(c.verify_input_bound(&w, 1, 1, v1, &sp[1].script)) == 0, String::new());
    ck("F71-02 consensus-mode mismatch rejected", code(c.verify_input_bound(&w, 2, 0, v0, &sp[0].script)) == 108, String::new());
    ck("F71-03 spent value mismatch rejected", code(c.verify_input_bound(&w, 1, 0, v0 + 1, &sp[0].script)) == 109, String::new());
    let mut s2 = sp[0].script.clone(); s2[5] ^= 1; ck("F71-04 spent scriptPubKey mismatch rejected", code(c.verify_input_bound(&w, 1, 0, v0, &s2)) == 109, String::new());
    ck("F72-01 wrong input association (input-0 spent output presented for index 1) rejected", code(c.verify_input_bound(&w, 1, 1, v0, &sp[0].script)) == 109, String::new());
    ck("F71-05 negative spent value rejected", code(c.verify_input_bound(&w, 1, 0, -1, &sp[0].script)) == 109, String::new());
    let mut w2 = w; w2[0] ^= 1; ck("F71-06 foreign/stale wtxid rejected", code(c.verify_input_bound(&w2, 1, 0, v0, &sp[0].script)) == 103, String::new());
    ck("F71-07 input index out of range rejected", code(c.verify_input_bound(&w, 1, 2, v0, &sp[0].script)) == 105, String::new());
    let mut h: *mut BqsCtx = std::ptr::null_mut(); let mut d = 0u32;
    let rc = unsafe { bqs_ctx_create(raw.as_ptr(), raw.len(), sb.as_ptr(), sb.len(), 1, &mut h, &mut d) };
    let v_ok = unsafe { bqs_ctx_verify_input_v2(h, w.as_ptr(), 1, 0, v0, sp[0].script.as_ptr(), sp[0].script.len(), &mut d) };
    let v_null = unsafe { bqs_ctx_verify_input_v2(h, w.as_ptr(), 1, 0, v0, std::ptr::null(), 0, &mut d) };
    let big = vec![0u8; 10_001]; let v_big = unsafe { bqs_ctx_verify_input_v2(h, w.as_ptr(), 1, 0, v0, big.as_ptr(), big.len(), &mut d) };
    let mut d2 = 0u32; let v_mode = unsafe { bqs_ctx_verify_input_v2(h, w.as_ptr(), 2, 0, v0, sp[0].script.as_ptr(), sp[0].script.len(), &mut d2) };
    unsafe { bqs_ctx_destroy(h) };
    ck("F71-08 v2 FFI contract (valid 0, null spk -1, spk>10000 -2, mode mismatch 1/108)", rc == 0 && v_ok == 0 && v_null == -1 && v_big == -2 && v_mode == 1 && d2 == 108, format!("rc={} ok={} null={} big={} mode={}/{}", rc, v_ok, v_null, v_big, v_mode, d2));
    counters::reset(); let c2 = TxAuthContext::new(&raw, &sb, 1).unwrap(); for i in 0..2 { let _ = c2.verify_input_bound(&w, 1, i, sp[i].value as i64, &sp[i].script); } let s = counters::snapshot();
    ck("F71-09 binding adds no per-input whole-context hashing (parse=1 txctx=1 sigv=2)", s[0] == 1 && s[3] == 1 && s[4] == 2, format!("{:?}", s));
    println!("SUMMARY pass={} fail={}", p, f);
}
