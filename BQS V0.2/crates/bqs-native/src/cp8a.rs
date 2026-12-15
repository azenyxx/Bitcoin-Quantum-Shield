//! BQS-001 CP8A — Native validation-hardening suite, FFI contract tests, scaling benchmark and Core-harness job export.
//! Child module of cp6 (reuses the CP6 synthetic builders unchanged). Synthetic data only.
use super::*;
use bqs_native::counters;
use bqs_native::ctx::*;
use std::time::Instant;

fn hx(b: &[u8]) -> String { b.iter().map(|x| format!("{:02x}", x)).collect() }
struct R { p: u32, f: u32 }
impl R { fn ck(&mut self, n: &str, ok: bool, d: impl std::fmt::Display) { if ok { self.p += 1 } else { self.f += 1 } println!("{} {} {}", if ok { "PASS" } else { "FAIL" }, n, d); } }
fn rawtx(tx: &Tx) -> Vec<u8> { serialize_tx(tx, true) }
fn ctxv(tx: &Tx, sp: &[TxOut], mode: u32) -> Result<TxAuthContext, CtxError> { TxAuthContext::new(&rawtx(tx), &serialize_spent(sp), mode) }
fn code(r: Result<(), CtxError>) -> u32 { match r { Ok(()) => 0, Err(e) => e.code() } }
fn snap() -> String { let s = counters::snapshot(); counters::NAMES.iter().zip(s.iter()).map(|(n, v)| format!("{}={}", n, v)).collect::<Vec<_>>().join(" ") }
fn ms(t0: Instant) -> f64 { t0.elapsed().as_secs_f64() * 1e3 }
fn flip_sig(tx: &mut Tx, i: usize) { let l = tx.inputs[i].witness[0].len(); tx.inputs[i].witness[0][l - 1] ^= 1; }

pub struct Fx { t: Tree, tx2: Tx, sp2: Vec<TxOut>, scale: Vec<(usize, Tx, Vec<TxOut>)>, md: Vec<(usize, Tx, Vec<TxOut>)>, mixed_good: (Tx, Vec<TxOut>), mixed_bad: (Tx, Vec<TxOut>) }
fn build() -> Fx {
    let t = tree320("CP8A-A");
    let (mut tx2, sp2) = mk_tx(&[t.spk.clone(), t.spk.clone()], "c8a-2in"); sign320(&t, &mut tx2, &sp2);
    let mut scale = vec![];
    for k in [1usize, 2, 4, 8, 16] { let (mut x, s) = mk_tx(&vec![t.spk.clone(); k], &format!("c8a-scale-{}", k)); sign320(&t, &mut x, &s); scale.push((k, x, s)); }
    let lh = leaf_hash_320(LEAF_VERSION_320, &t.leaf);
    let mut md = vec![];
    for d in [32usize, 33] {
        let sib: Vec<[u8; 40]> = (0..d).map(|i| h320(b"BQS-CP8A/sibling", &[i as u8])).collect(); let mut cur = lh; for s in &sib { cur = branch_320(&cur, s); }
        let (mut x, s) = mk_tx(&[native_spk_320(&cur)], &format!("c8a-md{}", d)); let sig = sign_input_320(&t.sk, &x, &s, 0, &t.leaf).unwrap();
        x.inputs[0].witness = vec![sig, t.leaf.clone(), control_block_320(LEAF_VERSION_320, &sib)]; md.push((d, x, s));
    }
    let mk_mixed = |w: Vec<u8>, tag: &str| { let (mut x, s) = mk_tx(&[t.spk.clone(), p2wsh_op1()], tag); sign320(&t, &mut x, &s); x.inputs[1].witness = vec![w]; (x, s) };
    let mixed_good = mk_mixed(vec![0x51], "c8a-mixed-good"); let mixed_bad = mk_mixed(vec![0x52], "c8a-mixed-bad");
    Fx { t, tx2, sp2, scale, md, mixed_good, mixed_bad }
}
fn ctx_verdict_like_verify_tx(tx: &Tx, sp: &[TxOut], mode: u32) -> bool {
    match ctxv(tx, sp, mode) { Err(_) => false, Ok(c) => (0..tx.inputs.len()).filter(|&i| sp[i].script.first() == Some(&OP_3)).all(|i| c.verify_input(Some(c.wtxid()), i).is_ok()) }
}
fn suite(fx: &Fx, r: &mut R) {
    let a = AlgId::SlhDsaSha2_256s; let lh = leaf_hash_320(LEAF_VERSION_320, &fx.t.leaf);
    let c = ctxv(&fx.tx2, &fx.sp2, 1).unwrap();
    for i in 0..2 { let u = auth_message_320(&fx.tx2, &fx.sp2, i, &lh, a).unwrap(); let k = auth_message_320_with_ctx(c.txctx320().unwrap(), i, &lh, a);
        r.ck(&format!("B01 cached==uncached BQSAM v2 bytes (input {})", i), u == k && k.len() == 138, format!("len={} sha256={}", k.len(), hx(&sha256d(&k)[..8]))); }
    r.ck("B02 valid authorization accepted (2 inputs, shared ctx)", (0..2).all(|i| c.verify_input(Some(c.wtxid()), i).is_ok()), "");
    let mut x = fx.tx2.clone(); x.outputs[0].value -= 1; r.ck("B03a modified amount rejected", code(ctxv(&x, &fx.sp2, 1).unwrap().verify_input(None, 0)) == 15, "");
    let mut x = fx.tx2.clone(); let l = x.outputs[0].script.len(); x.outputs[0].script[l - 1] ^= 1; r.ck("B03b modified recipient rejected", code(ctxv(&x, &fx.sp2, 1).unwrap().verify_input(None, 0)) == 15, "");
    let mut s = fx.sp2.clone(); s[1].value += 1; r.ck("B04a modified spent amount (other input) rejected", code(ctxv(&fx.tx2, &s, 1).unwrap().verify_input(None, 0)) == 15, "");
    let mut s = fx.sp2.clone(); s[0].value -= 1; r.ck("B04b modified spent amount (own input) rejected", code(ctxv(&fx.tx2, &s, 1).unwrap().verify_input(None, 0)) == 15, "");
    let mut x = fx.tx2.clone(); let w0 = x.inputs[0].witness[0].clone(); x.inputs[0].witness[0] = x.inputs[1].witness[0].clone(); x.inputs[1].witness[0] = w0;
    let cx = ctxv(&x, &fx.sp2, 1).unwrap(); r.ck("B05 cross-input replay rejected", code(cx.verify_input(None, 0)) == 15 && code(cx.verify_input(None, 1)) == 15, "");
    let (jobs, _p) = build_jobs();
    let v256 = jobs.iter().find(|j| j.kind == "IN" && j.expect && j.spent.get(j.n).map(|o| o.script.len()) == Some(34));
    match v256 { Some(j) => { r.ck("B06a reference profile forbidden in Bqs320Only mode", code(ctxv(&j.tx, &j.spent, 1).unwrap().verify_input(None, j.n)) == 104, &j.label);
                              r.ck("B06b reference profile accepted in Research256And320 mode", code(ctxv(&j.tx, &j.spent, 2).unwrap().verify_input(None, j.n)) == 0, &j.label); }
                 None => r.ck("B06a/b valid 256 job present", false, "none") }
    let ins: Vec<_> = jobs.iter().filter(|j| j.kind == "IN" || j.kind == "TX").collect(); let mut mism = vec![];
    for j in &ins { let old = rust_verdict(j).0; let new = if j.kind == "TX" { ctx_verdict_like_verify_tx(&j.tx, &j.spent, 2) } else { ctxv(&j.tx, &j.spent, 2).map(|c| c.verify_input(Some(c.wtxid()), j.n).is_ok()).unwrap_or(false) }; if old != new { mism.push(j.label.clone()); } }
    r.ck("B06c all CP6 IN+TX jobs: shared-context verdict == historical Rust verdict (incl. cross-profile replay cases)", mism.is_empty(), format!("{} jobs, mismatches {:?}", ins.len(), mism));
    let (_, xb, sb) = &fx.scale[1]; let cb = ctxv(xb, sb, 1).unwrap();
    r.ck("B07 stale context rejected (ctx A, wtxid of tx B)", code(c.verify_input(Some(cb.wtxid()), 0)) == 103, "");
    r.ck("B08 context isolation (distinct commitments; own ctx valid)", c.txctx320() != cb.txctx320() && cb.verify_input(Some(cb.wtxid()), 0).is_ok() && code(cb.verify_input(Some(c.wtxid()), 0)) == 103, "");
    r.ck("B09a missing spent output -> context creation fails closed", matches!(TxAuthContext::new(&rawtx(&fx.tx2), &serialize_spent(&fx.sp2[..1]), 1), Err(CtxError::CountMismatch { .. })), "");
    let mut sp3 = fx.sp2.clone(); sp3.push(fx.sp2[0].clone()); r.ck("B09b surplus spent output -> fails closed", matches!(TxAuthContext::new(&rawtx(&fx.tx2), &serialize_spent(&sp3), 1), Err(CtxError::CountMismatch { .. })), "");
    // C — validation-path safety
    let src = [include_str!("lib.rs"), include_str!("ctx.rs")];
    r.ck("C01 no mutable global hook / static mut in Native validation path", src.iter().all(|s| !s.contains("static mut") && !s.contains("experimental_hook")), "");
    let mut x = fx.tx2.clone(); x.inputs[0].witness = vec![vec![0u8; 10]]; r.ck("C02a garbage witness on native input rejected (no fallback)", code(ctxv(&x, &fx.sp2, 1).unwrap().verify_input(None, 0)) == 6, "");
    r.ck("C02b unsupported consensus modes rejected", [0u32, 3, 0xffff_ffff].iter().all(|m| matches!(ctxv(&fx.tx2, &fx.sp2, *m), Err(CtxError::BadMode(_)))), "");
    let (mut xl, mut sl) = (fx.tx2.clone(), fx.sp2.clone()); sl[0].script = [vec![OP_3, 30], vec![7u8; 30]].concat(); let _ = &mut xl;
    r.ck("C02c invalid v3 program length rejected", code(ctxv(&xl, &sl, 1).unwrap().verify_input(None, 0)) == 19, "");
    let (_, x16, s16) = &fx.scale[4]; let mut x16b = x16.clone(); flip_sig(&mut x16b, 7);
    let (cg, cbad) = (ctxv(x16, s16, 1).unwrap(), ctxv(&x16b, s16, 1).unwrap());
    let seq: Vec<u32> = (0..16).map(|i| code(cg.verify_input(None, i))).chain((0..16).map(|i| code(cbad.verify_input(None, i)))).collect();
    let par: Vec<Vec<u32>> = std::thread::scope(|sc| { let hs: Vec<_> = (0..8).map(|t| { let (cg, cbad) = (&cg, &cbad); sc.spawn(move || { let mut o: Vec<(usize, u32)> = (0..32).map(|j| { let i = (j + t * 5) % 32; (i, if i < 16 { code(cg.verify_input(None, i)) } else { code(cbad.verify_input(None, i - 16)) }) }).collect(); o.sort(); o.into_iter().map(|x| x.1).collect::<Vec<u32>>() }) }).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
    r.ck("C03 parallel verification deterministic (8 threads x 32 verdicts, rotated order)", par.iter().all(|p| *p == seq) && seq[..16].iter().all(|&v| v == 0) && seq[16 + 7] == 15 && seq.iter().filter(|&&v| v != 0).count() == 1, format!("bad index verdict={}", seq[23]));
    // FFI contract
    let live0 = { let s = counters::snapshot(); s[5] - s[6] };
    let (tb, sbb) = (rawtx(x16), serialize_spent(s16)); let mut h: *mut BqsCtx = std::ptr::null_mut(); let mut d = 0u32;
    let rc = unsafe { bqs_ctx_create(tb.as_ptr(), tb.len(), sbb.as_ptr(), sbb.len(), 1, &mut h, &mut d) };
    let w = sha256d(&tb); let hv = h as usize;
    let res: Vec<i32> = std::thread::scope(|sc| { let hs: Vec<_> = (0..4).map(|t| { let w = &w; sc.spawn(move || (0..16u32).map(|i| unsafe { bqs_ctx_verify_input(hv as *const BqsCtx, w.as_ptr(), (i + t) % 16, std::ptr::null_mut()) }).sum::<i32>()) }).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
    unsafe { bqs_ctx_destroy(h) };
    r.ck("C04 FFI handle shared read-only across 4 threads during its lifetime, then destroyed", rc == 0 && res.iter().all(|&x| x == 0), format!("rc={} sums={:?}", rc, res));
    let trunc = &tb[..tb.len() - 5]; let mut h2: *mut BqsCtx = 1 as *mut BqsCtx; let rc2 = unsafe { bqs_ctx_create(trunc.as_ptr(), trunc.len(), sbb.as_ptr(), sbb.len(), 1, &mut h2, &mut d) };
    let live1 = { let s = counters::snapshot(); s[5] - s[6] };
    r.ck("C05 failure path: out=NULL, no live context leaked", rc2 == -3 && h2.is_null() && live1 == live0, format!("rc={} live {}->{}", rc2, live0, live1));
    let mut o: *mut BqsCtx = std::ptr::null_mut(); let p = tb.as_ptr(); let sp = sbb.as_ptr(); let mut tbx = tb.clone(); tbx.push(0);
    let short = serialize_spent(&s16[..15]);
    let cases: Vec<(&str, i32, i32)> = vec![
        ("null tx", unsafe { bqs_ctx_create(std::ptr::null(), tb.len(), sp, sbb.len(), 1, &mut o, &mut d) }, -1),
        ("null out", unsafe { bqs_ctx_create(p, tb.len(), sp, sbb.len(), 1, std::ptr::null_mut(), &mut d) }, -1),
        ("tx_len 0", unsafe { bqs_ctx_create(p, 0, sp, sbb.len(), 1, &mut o, &mut d) }, -2),
        ("tx_len > MAX_TX_BYTES", unsafe { bqs_ctx_create(p, MAX_TX_BYTES + 1, sp, sbb.len(), 1, &mut o, &mut d) }, -2),
        ("spent_len > MAX", unsafe { bqs_ctx_create(p, tb.len(), sp, MAX_SPENT_BYTES + 1, 1, &mut o, &mut d) }, -2),
        ("trailing byte", unsafe { bqs_ctx_create(tbx.as_ptr(), tbx.len(), sp, sbb.len(), 1, &mut o, &mut d) }, -3),
        ("bad mode", unsafe { bqs_ctx_create(p, tb.len(), sp, sbb.len(), 9, &mut o, &mut d) }, -6),
        ("spent count mismatch", unsafe { bqs_ctx_create(p, tb.len(), short.as_ptr(), short.len(), 1, &mut o, &mut d) }, -5),
        ("verify null ctx", unsafe { bqs_ctx_verify_input(std::ptr::null(), w.as_ptr(), 0, &mut d) }, -1),
    ];
    let mut okc = true; for (n, got, exp) in &cases { if got != exp { okc = false; println!("   case {} got {} expected {}", n, got, exp); } }
    let mut h3: *mut BqsCtx = std::ptr::null_mut(); unsafe { bqs_ctx_create(p, tb.len(), sp, sbb.len(), 1, &mut h3, &mut d) };
    let mut d1 = 0; let r_null_w = unsafe { bqs_ctx_verify_input(h3, std::ptr::null(), 0, &mut d1) };
    let mut d2 = 0; let r_idx = unsafe { bqs_ctx_verify_input(h3, w.as_ptr(), 16, &mut d2) };
    let bad_w = [0u8; 32]; let r_stale = unsafe { bqs_ctx_verify_input(h3, bad_w.as_ptr(), 0, std::ptr::null_mut()) };
    unsafe { bqs_ctx_destroy(h3); bqs_ctx_destroy(std::ptr::null_mut()); }
    let live2 = { let s = counters::snapshot(); s[5] - s[6] };
    r.ck("C06 malformed buffers/arguments rejected within FFI contract", okc && r_null_w == -1 && r_idx == 1 && d2 == 105 && r_stale == -8 && live2 == live0, format!("{} create cases; null wtxid={} idx16={}/{} stale={} live={}", cases.len(), r_null_w, r_idx, d2, r_stale, live2));
    // counters: shared ctx vs legacy per-input FFI
    counters::reset(); let mut h4: *mut BqsCtx = std::ptr::null_mut(); unsafe { bqs_ctx_create(p, tb.len(), sp, sbb.len(), 1, &mut h4, &mut d) };
    for i in 0..16u32 { unsafe { bqs_ctx_verify_input(h4, w.as_ptr(), i, std::ptr::null_mut()) }; } unsafe { bqs_ctx_destroy(h4) }; let sn = counters::snapshot(); let sctx = snap();
    counters::reset(); for i in 0..16u32 { unsafe { bqs_ffi_verify_input(p, tb.len(), sp, sbb.len(), i, std::ptr::null_mut()) }; } let so = counters::snapshot(); let sleg = snap();
    r.ck("C07 operation counts k=16: shared ctx parse=1 spent_parse=1 txctx=1 sigv=16; legacy per-input parse=16 txctx=16", sn[0] == 1 && sn[7] == 1 && sn[3] == 1 && sn[4] == 16 && so[0] == 16 && so[3] == 16 && so[4] == 16, format!("\n   ctx: {}\n   legacy: {}", sctx, sleg));
}
fn bench(fx: &Fx) {
    println!("BENCH env: release, single thread unless stated; SLH-DSA-SHA2-256s via RustCrypto slh-dsa 0.1.0 (unaudited); synthetic txs; Rust-side path (Core-side measured by the C++ harness)");
    for (k, x, s) in &fx.scale {
        let (tb, sb) = (rawtx(x), serialize_spent(s)); let w = sha256d(&tb);
        counters::reset(); let t0 = Instant::now(); for i in 0..*k as u32 { unsafe { bqs_ffi_verify_input(tb.as_ptr(), tb.len(), sb.as_ptr(), sb.len(), i, std::ptr::null_mut()) }; } let leg = ms(t0); let cl = counters::snapshot();
        let mut cold = vec![]; for _ in 0..5 { let t0 = Instant::now(); let c = TxAuthContext::new(&tb, &sb, 1).unwrap(); cold.push(ms(t0)); drop(c); } cold.sort_by(|a, b| a.partial_cmp(b).unwrap());
        counters::reset(); let t0 = Instant::now(); let c = TxAuthContext::new(&tb, &sb, 1).unwrap(); let mut ok = true; for i in 0..*k { ok &= c.verify_input(Some(&w), i).is_ok(); } let tot = ms(t0); let cc = counters::snapshot();
        let mut xb = x.clone(); flip_sig(&mut xb, 0); let cb = ctxv(&xb, s, 1).unwrap(); let t0 = Instant::now(); let bad = cb.verify_input(None, 0).is_err(); let inv = ms(t0);
        println!("BENCH k={:>2} tx_bytes={} spent_bytes={} legacy_total_ms={:.2} [parse={} txctx={} sigv={} parse_bytes={}] ctx_cold_median_ms={:.3} ctx_total_ms={:.2} per_input_ms={:.3} [parse={} txctx={} sigv={} parse_bytes={}] invalid_sig_ms={:.3} valid={} invalid_rejected={}",
                 k, tb.len(), sb.len(), leg, cl[0], cl[3], cl[4], cl[1], cold[2], tot, (tot - cold[2]) / *k as f64, cc[0], cc[3], cc[4], cc[1], inv, ok, bad);
    }
    for (d, x, s) in &fx.md { let c = ctxv(x, s, 1).unwrap(); let t0 = Instant::now(); let r = code(c.verify_input(None, 0)); println!("BENCH proof_depth={} verdict_code={} ms={:.3}", d, r, ms(t0)); }
    let mut x = fx.tx2.clone(); let l = x.inputs[0].witness[2].len(); x.inputs[0].witness[2].truncate(l - 3); let c = ctxv(&x, &fx.sp2, 1).unwrap(); let t0 = Instant::now(); let r = code(c.verify_input(None, 0)); println!("BENCH malformed_control_block verdict_code={} ms={:.4}", r, ms(t0));
    for (n, (x, s)) in [("mixed_good", &fx.mixed_good), ("mixed_bad_conventional", &fx.mixed_bad)] { let c = ctxv(x, s, 1).unwrap(); let t0 = Instant::now(); let r = code(c.verify_input(None, 0)); println!("BENCH {} native_input_code={} ms={:.3} (conventional input validated by Core interpreter, see harness)", n, r, ms(t0)); }
    if let Ok(st) = std::fs::read_to_string("/proc/self/status") { for l in st.lines() { if l.starts_with("VmHWM") { println!("BENCH {}", l.replace('\t', " ")); } } }
}
fn export(fx: &Fx, path: &str) {
    let mut out = String::new(); let mut add = |g: &str, l: &str, e: bool, n: i64, m: u32, x: &Tx, s: &[TxOut]| out.push_str(&format!("{}|{}|{}|{}|{}|{}|{}\n", g, l, e as u8, n, m, hx(&rawtx(x)), hx(&serialize_spent(s))));
    let (jobs, _) = build_jobs(); let mut n_cp6 = 0;
    for j in jobs.iter().filter(|j| j.kind == "IN" || j.kind == "TX") { add("CP6", &format!("{}:{}", j.kind, j.label), j.expect, if j.kind == "TX" { -1 } else { j.n as i64 }, 2, &j.tx, &j.spent); n_cp6 += 1; }
    add("N8A", "valid-2in", true, -1, 1, &fx.tx2, &fx.sp2);
    let mut x = fx.tx2.clone(); flip_sig(&mut x, 0); add("N8A", "invalid-signature", false, 0, 1, &x, &fx.sp2);
    let mut x = fx.tx2.clone(); let l = x.outputs[0].script.len(); x.outputs[0].script[l - 1] ^= 1; add("N8A", "modified-recipient", false, 0, 1, &x, &fx.sp2);
    let mut x = fx.tx2.clone(); x.outputs[0].value -= 1; add("N8A", "modified-amount", false, 0, 1, &x, &fx.sp2);
    let mut x = fx.tx2.clone(); let w0 = x.inputs[0].witness[0].clone(); x.inputs[0].witness[0] = x.inputs[1].witness[0].clone(); x.inputs[1].witness[0] = w0; add("N8A", "cross-input-replay", false, 0, 1, &x, &fx.sp2);
    add("N8A", "mixed-conventional-native-good", true, -1, 1, &fx.mixed_good.0, &fx.mixed_good.1);
    add("N8A", "mixed-conventional-bad(conventional failure, not PQ)", false, -1, 1, &fx.mixed_bad.0, &fx.mixed_bad.1);
    for (d, x, s) in &fx.md { add("N8A", &format!("proof-depth-{}", d), *d <= MAX_DEPTH_320, 0, 1, x, s); }
    if let Some(j) = jobs.iter().find(|j| j.kind == "IN" && j.expect && j.spent.get(j.n).map(|o| o.script.len()) == Some(34)) {
        add("N8A", "reference-profile-in-320-only-mode", false, j.n as i64, 1, &j.tx, &j.spent); add("N8A", "reference-profile-in-research-mode", true, j.n as i64, 2, &j.tx, &j.spent); }
    for (k, x, s) in &fx.scale { add("SCALE", &format!("k{}", k), true, -1, 1, x, s); let mut xb = x.clone(); flip_sig(&mut xb, k - 1); add("SCALE", &format!("k{}-last-invalid", k), false, -1, 1, &xb, s); }
    std::fs::write(path, out).unwrap(); println!("EXPORT {} cp6_in_jobs={} kinds={:?}", path, n_cp6, { let mut v: Vec<&str> = jobs.iter().map(|j| j.kind).collect(); v.sort(); v.dedup(); v });
}
pub fn run(outdir: &str) {
    let t0 = Instant::now(); let fx = build(); println!("BUILD synthetic fixtures signed in {:.1} s", t0.elapsed().as_secs_f64());
    let mut r = R { p: 0, f: 0 }; suite(&fx, &mut r); bench(&fx); export(&fx, &format!("{}/jobs8a.txt", outdir));
    println!("SUMMARY pass={} fail={}", r.p, r.f);
}
