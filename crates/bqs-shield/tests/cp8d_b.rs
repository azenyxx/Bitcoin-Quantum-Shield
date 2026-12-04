//! BQS CP8D-B active Shield release suite (F-83..F-88 + the corrected c03 scenario). Synthetic fixtures only.
use bqs_shield::synth::*;
use bqs_shield::*;
use serde_json::json;
fn u(l: &str, amt: u64, spk: &[u8], h: &str) -> serde_json::Value { json!({"txid": txid(l), "vout": 0, "amount_sat": amt, "script_pubkey": hex::encode(spk), "history": h}) }
fn load(v: serde_json::Value) -> Result<(Fixture, String), ShieldError> { load_fixture(v.to_string().as_bytes()) }
fn fx(utxos: serde_json::Value, ev: serde_json::Value) -> serde_json::Value { json!({"format": FIXTURE_FORMAT, "synthetic": true, "evidence": ev, "utxos": utxos}) }
fn ev() -> serde_json::Value { json!({"source": "synthetic-cp8d-b"}) }
fn plan_of(v: serde_json::Value, fr: u64) -> Result<Plan, ShieldError> { let (f, s) = load(v)?; plan(&f, &s, fr) }
fn scan1(v: serde_json::Value) -> ScanReport { let (f, s) = load(v).unwrap(); scan(&f, &s).unwrap() }
fn with_dest(d: serde_json::Value) -> serde_json::Value { let mut v = fx(json!([u("in", 400_000, &p2wpkh(&key("cp8db-in")), "complete")]), ev()); v["destination"] = d; v }
fn dest_err(d: serde_json::Value) -> String { match plan_of(with_dest(d), 2) { Err(ShieldError::InvalidDestination(m)) => m, x => panic!("expected InvalidDestination, got {:?}", x.map(|p| p.plan_status)) } }
fn sd(s: &[u8], spk: Vec<u8>) -> serde_json::Value { json!({"script_pubkey": hex::encode(spk), "script": hex::encode(s)}) }
// ---------------- F-83 P2SH spendability
#[test] fn f83_p2sh_redeem_script_limits() {
    let k1 = key("f83a"); let s1 = single(&k1); assert!(plan_of(with_dest(sd(&s1, p2sh(&s1))), 2).is_ok());
    let ks15: Vec<Vec<u8>> = (0..15).map(|i| key(&format!("f83k{}", i))).collect(); let m15 = multisig(15, &ks15); assert_eq!(m15.len(), 513); assert!(plan_of(with_dest(sd(&m15, p2sh(&m15))), 2).is_ok());
    let ks16: Vec<Vec<u8>> = (0..16).map(|i| key(&format!("f83k{}", i))).collect(); let m16 = multisig(16, &ks16); assert_eq!(m16.len(), 547); assert!(dest_err(sd(&m16, p2sh(&m16))).contains("520"));
    let r = scan1(fx(json!([u("x", 9_000, &p2sh(&m16), "complete")]), json!({"source": "s", "known_scripts": [hex::encode(&m16)]}))); assert_eq!((r.assessments[0].risk, r.assessments[0].migration_eligibility), (Risk::Unsupported, Eligibility::Ineligible)); assert!(r.assessments[0].evidence_notes[0].contains("UNSPENDABLE"));
    let csv = [vec![0x21], key("f83c"), vec![0xad, 0x51]].concat(); assert!(dest_err(sd(&csv, p2sh(&csv))).contains("unknown inner script"));
    let ws = vec![0x51; 3_601]; assert!(dest_err(sd(&ws, p2wsh(&ws))).contains("3,600"));
    let ku: Vec<Vec<u8>> = (0..3).map(|i| uncompressed(&key(&format!("f83u{}", i)))).collect(); let mu = multisig(2, &ku); assert!(plan_of(with_dest(sd(&mu, p2sh(&mu))), 2).is_ok()); }
// ---------------- F-84 SegWit v0 compressed-key policy (relay policy, not consensus)
#[test] fn f84_segwit_v0_key_policy() { let k = key("f84"); let ku = uncompressed(&k);
    let s = single(&ku); assert!(dest_err(sd(&s, p2wsh(&s))).contains("WITNESS_PUBKEYTYPE"));
    let s = single(&k); assert!(plan_of(with_dest(sd(&s, p2wsh(&s))), 2).is_ok());
    let m = multisig(1, &[key("f84b"), uncompressed(&key("f84c"))]); assert!(dest_err(sd(&m, p2wsh(&m))).contains("WITNESS_PUBKEYTYPE"));
    assert!(dest_err(json!({"script_pubkey": hex::encode(p2wpkh(&ku)), "pubkey": hex::encode(&ku)})).contains("compressed"));
    let w = wrapped_wpkh(&ku); assert!(dest_err(json!({"script_pubkey": hex::encode(p2sh(&w)), "script": hex::encode(&w), "pubkey": hex::encode(&ku)})).contains("compressed"));
    let r = scan1(fx(json!([u("a", 50_000, &p2wpkh(&ku), "complete")]), json!({"source": "s", "known_scripts": [hex::encode(single(&ku))]}))); assert_eq!(r.assessments[0].migration_eligibility, Eligibility::Ineligible); assert!(r.assessments[0].evidence_notes.iter().any(|n| n.contains("relay policy")));
    let r = scan1(fx(json!([u("a", 50_000, &p2wsh(&single(&ku)), "complete")]), json!({"source": "s", "known_scripts": [hex::encode(single(&ku))]}))); assert_eq!(r.assessments[0].migration_eligibility, Eligibility::Ineligible); }
// ---------------- F-85 exposure-index completeness (recognized templates only)
#[test] fn f85_bare_multisig_and_unrecognized_scripts() { let (a, b) = (key("f85a"), key("f85b")); let bm = multisig(1, &[a.clone(), b]);
    let r = scan1(fx(json!([u("m", 50_000, &bm, "complete"), u("w", 50_000, &p2wpkh(&a), "complete")]), ev()));
    assert_eq!(r.assessments[0].risk, Risk::Unsupported); assert!(r.assessments[0].evidence_notes[0].contains("bare CHECKMULTISIG recognized"));
    assert_eq!(r.assessments[1].risk, Risk::Critical); assert!(r.assessments[1].exposure_provenance.contains(&"bare_multisig_output".to_string()));
    let c = key("f85c"); let un = [vec![0x21], c.clone(), vec![0xad, 0x51]].concat(); let v = fx(json!([u("w", 50_000, &p2wpkh(&c), "complete")]), json!({"source": "s", "revealed_scripts": [hex::encode(&un)]}));
    let (f, h) = load(v).unwrap(); assert_eq!(scan(&f, &h).unwrap().assessments[0].risk, Risk::Conditional); assert!(serde_json::to_string(&policy_check(&f, &h).unwrap()).unwrap().contains("POSSIBLE_KEY_IN_UNRECOGNIZED_SCRIPT"));
    let bad = multisig(1, &[invalid_key("f85"), key("f85d")]); let r = scan1(fx(json!([u("m", 50_000, &bad, "complete"), u("w", 50_000, &p2wpkh(&key("f85d")), "complete")]), ev())); assert_eq!(r.assessments[1].risk, Risk::Critical); }
// ---------------- F-86 corrected c03 scenario (active gate)
fn c03_base() -> serde_json::Value { json!([u("p1", 120_000, &p2pk(&key("p1")), "none"), u("p2", 80_000, &p2wpkh(&key("p2")), "complete"), u("p3", 50_000, &p2tr("p3"), "none")]) }
fn c03(change: serde_json::Value) -> Result<Plan, ShieldError> { let mut v = fx(c03_base(), ev()); v["destination"] = json!({"script_pubkey": hex::encode(p2wpkh(&key("dest"))), "amount_sat": 100_000}); v["change"] = change; plan_of(v, 3) }
#[test] fn f86_p2wsh_change_gate() { let ks = single(&key("chg"));
    assert!(matches!(c03(json!({"script_pubkey": hex::encode(p2wsh(&ks))})), Err(ShieldError::InvalidChange(m)) if m.contains("inner script")));
    assert!(matches!(c03(json!({"script_pubkey": hex::encode(p2wsh(&ks)), "script": hex::encode(single(&key("other")))})), Err(ShieldError::InvalidChange(m)) if m.contains("SCRIPT_COMMITMENT_MISMATCH")));
    let p = c03(json!({"script_pubkey": hex::encode(p2wsh(&ks)), "script": hex::encode(&ks)})).unwrap(); assert_eq!(p.outputs.len(), 2);
    let outs: u64 = p.outputs.iter().map(|o| o.amount_sat).sum(); assert_eq!(outs + p.estimated_fee_sat, p.total_input_sat); assert_eq!(p.total_input_sat, 250_000); }
// ---------------- F-87 output privacy
#[test] fn f87_no_free_form_echo() { let mut v = with_dest(json!({"script_pubkey": hex::encode(p2wpkh(&key("f87d")))})); v["evidence"]["source"] = json!("SECRETSYNTH-private-note");
    let (f, h) = load(v).unwrap(); let all = serde_json::to_string(&scan(&f, &h).unwrap()).unwrap() + &serde_json::to_string(&plan(&f, &h, 2).unwrap()).unwrap() + &serde_json::to_string(&policy_check(&f, &h).unwrap()).unwrap();
    assert!(!all.contains("SECRETSYNTH") && all.contains("declared source (sha256:"));
    let exe = env!("CARGO_BIN_EXE_bqs-shield"); let o = std::process::Command::new(exe).args(["scan", "--input", "/nonexistent/SECRETSYNTHpath.json"]).output().unwrap();
    assert_ne!(o.status.code(), Some(0)); assert!(!String::from_utf8_lossy(&o.stdout).contains("SECRETSYNTH") && !String::from_utf8_lossy(&o.stderr).contains("SECRETSYNTH")); }
// ---------------- F-88 typed-API aggregate bound
#[test] fn f88_typed_aggregate_bound() {
    let mk = |extra: usize| -> FixtureInput { let mut ks: Vec<String> = vec!["51".repeat(10_000); 838]; ks.push("51".repeat(8_597)); if extra > 0 { ks.push("51".repeat(extra)); }
        serde_json::from_value(json!({"format": FIXTURE_FORMAT, "synthetic": true, "evidence": {"source": "s", "known_scripts": ks}, "utxos": []})).unwrap() };
    let at = mk(0); assert_eq!(aggregate_input_bytes(&at), Some(MAX_AGGREGATE_INPUT_BYTES as u64)); assert!(Fixture::validate(at).is_ok());
    let over = mk(1); assert_eq!(aggregate_input_bytes(&over), Some(MAX_AGGREGATE_INPUT_BYTES as u64 + 2)); assert!(matches!(Fixture::validate(over), Err(ShieldError::InputTooLarge { .. }))); }
