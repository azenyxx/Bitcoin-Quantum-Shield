//! BQS CP8D-B-R1 active historical regression suite (F-99). Ported from historical/cp7_tests.rs (sha256 03aa8000...67e7, unmodified):
//! 34 tests verbatim; c03 replaced by c03_partial_with_change_v3 (4-part witnessScript gate); c12 replaced by c12_conservation_property_nonvacuous.
use bqs_shield::synth::*;
use bqs_shield::*;
use serde_json::json;
fn fx(utxos: serde_json::Value, ev: serde_json::Value, dest: Option<Vec<u8>>, amt: Option<u64>, change: Option<Vec<u8>>) -> (Fixture, String) {
    let mut v = json!({"format": FIXTURE_FORMAT, "synthetic": true, "evidence": ev, "utxos": utxos});
    if let Some(d) = dest { v["destination"] = json!({"script_pubkey": hex::encode(d), "amount_sat": amt}); }
    if let Some(c) = change { v["change"] = json!({"script_pubkey": hex::encode(c)}); }
    load_fixture(v.to_string().as_bytes()).unwrap()
}
fn u(l: &str, amt: u64, spk: &[u8], h: &str) -> serde_json::Value { json!({"txid": txid(l), "vout": 0, "amount_sat": amt, "script_pubkey": hex::encode(spk), "history": h}) }
fn one(spk: &[u8], h: &str, ev: serde_json::Value) -> Assessment { let (f, s) = fx(json!([u("x", 50_000, spk, h)]), ev, None, None, None); scan(&f, &s).unwrap().assessments.remove(0) }
fn ev() -> serde_json::Value { json!({"source": "synthetic"}) }
fn plan_c(utxos: serde_json::Value, dest: Vec<u8>, amt: Option<u64>, change: serde_json::Value, fr: u64) -> Result<Plan, ShieldError> { let mut v = json!({"format": FIXTURE_FORMAT, "synthetic": true, "evidence": ev(), "utxos": utxos});
    v["destination"] = json!({"script_pubkey": hex::encode(dest), "amount_sat": amt}); v["change"] = change; let (f, s) = load_fixture(v.to_string().as_bytes())?; plan(&f, &s, fr) }
// ---------------- A. classification
#[test] fn a01_p2pk() { let a = one(&p2pk(&key("a")), "none", ev()); assert_eq!((a.script_type, a.exposure, a.risk), (ScriptType::P2pk, Exposure::ConfirmedExposed, Risk::Critical)); }
#[test] fn a02_p2pkh_previously_exposed() { let k = key("b"); let a = one(&p2pkh(&k), "complete", json!({"source": "s", "revealed_pubkeys": [hex::encode(&k)]})); assert_eq!((a.exposure, a.risk), (Exposure::ConfirmedExposed, Risk::Critical)); }
#[test] fn a03_p2pkh_incomplete_history() { let a = one(&p2pkh(&key("c")), "incomplete", ev()); assert_eq!((a.exposure, a.risk, a.confidence), (Exposure::Unknown, Risk::Unknown, Confidence::Low)); }
#[test] fn a04_p2wpkh_previously_exposed() { let k = key("d"); let a = one(&p2wpkh(&k), "none", json!({"source": "s", "revealed_pubkeys": [hex::encode(&k)]})); assert_eq!(a.risk, Risk::Critical); }
#[test] fn a05_p2wpkh_fresh_bounded() { let a = one(&p2wpkh(&key("e")), "complete", ev()); assert_eq!((a.exposure, a.risk), (Exposure::NotObservedExposed, Risk::Conditional)); assert!(a.evidence_notes.iter().any(|n| n.contains("NOT proof"))); }
#[test] fn a06_p2sh_known_and_unknown() { let s = single(&key("f")); let a = one(&p2sh(&s), "complete", json!({"source": "s", "known_scripts": [hex::encode(&s)]})); assert_eq!(a.risk, Risk::Conditional);
    let b = one(&p2sh(&s), "complete", ev()); assert_eq!((b.exposure, b.risk, b.migration_eligibility), (Exposure::Unknown, Risk::Unknown, Eligibility::RequiresScript)); }
#[test] fn a07_p2wsh_known_and_unknown() { let (k1, k2, k3) = (key("g1"), key("g2"), key("g3")); let s = multisig(2, &[k1.clone(), k2, k3]);
    let a = one(&p2wsh(&s), "complete", json!({"source": "s", "known_scripts": [hex::encode(&s)], "revealed_pubkeys": [hex::encode(&k1)]})); assert_eq!((a.exposure, a.risk), (Exposure::ConfirmedExposed, Risk::High));
    let b = one(&p2wsh(&s), "complete", ev()); assert_eq!(b.risk, Risk::Unknown); }
#[test] fn a08_p2tr() { let a = one(&p2tr("t"), "complete", ev()); assert_eq!((a.exposure, a.risk), (Exposure::ConfirmedExposed, Risk::Critical)); assert!(a.evidence_notes[0].contains("NUMS")); }
#[test] fn a09_unknown_witness() { let a = one(&[vec![0x52, 0x20], vec![1; 32]].concat(), "complete", ev()); assert_eq!((a.script_type, a.risk), (ScriptType::WitnessUnknown, Risk::Unsupported)); }
#[test] fn a10_bqs_native_experimental() { for p in [vec![0x53, 0x20], vec![0x53, 0x28]] { let l = p[1] as usize; let a = one(&[p, vec![9; l]].concat(), "complete", ev()); assert_eq!((a.script_type, a.risk, a.migration_eligibility), (ScriptType::BqsNativeExperimental, Risk::Unsupported, Eligibility::Ineligible)); } }
#[test] fn a11_malformed_and_unsupported() { let a = one(&[0x6a, 0x04, 1, 2, 3, 4], "none", ev()); assert_eq!(a.risk, Risk::Unsupported); let b = one(&[0xff, 0x01], "none", ev()); assert_eq!(b.script_type, ScriptType::Nonstandard);
    let s = vec![0x4c, 0xff, 0x01]; let c = one(&p2sh(&s), "complete", json!({"source": "s", "known_scripts": [hex::encode(&s)]})); assert_eq!(c.risk, Risk::Unsupported);
    let bad = json!({"format": FIXTURE_FORMAT, "synthetic": true, "utxos": [{"txid": txid("z"), "vout": 0, "amount_sat": 1, "script_pubkey": "zz"}]}); assert!(matches!(load_fixture(bad.to_string().as_bytes()), Err(ShieldError::InvalidHex(_)))); }
// ---------------- B. evidence
#[test] fn b01_missing_history_never_safe() { for h in ["incomplete", "none"] { for spk in [p2pkh(&key("h")), p2wpkh(&key("h2"))] { let a = one(&spk, h, ev()); assert!(a.exposure != Exposure::NotObservedExposed && a.risk != Risk::Conditional); } } }
#[test] fn b02_explicit_exposure_overrides() { let k = key("i"); let (f, s) = fx(json!([u("a", 1000, &p2wpkh(&k), "none")]), json!({"source": "s", "revealed_pubkeys": [hex::encode(&k)]}), None, None, None);
    let r = scan(&f, &s).unwrap(); assert_eq!(r.assessments[0].exposure, Exposure::ConfirmedExposed); assert_eq!(r.contradictions.len(), 1); }
#[test] fn b03_cross_type_reuse() { let k = key("j"); let (f, s) = fx(json!([u("a", 1000, &p2pk(&k), "complete"), u("b", 1000, &p2wpkh(&k), "complete"), u("c", 1000, &p2pkh(&k), "complete")]), ev(), None, None, None);
    let r = scan(&f, &s).unwrap(); assert!(r.assessments.iter().all(|a| a.risk == Risk::Critical)); assert!(r.assessments[1].evidence_notes.iter().any(|n| n.contains("CROSS_TYPE"))); }
#[test] fn b04_key_reuse_without_reveal_is_high() { let k = key("k"); let (f, s) = fx(json!([u("a", 1000, &p2wpkh(&k), "complete"), u("b", 1000, &p2pkh(&k), "complete")]), ev(), None, None, None);
    assert!(scan(&f, &s).unwrap().assessments.iter().all(|a| a.risk == Risk::High && a.exposure == Exposure::PossiblyExposed)); }
#[test] fn b05_contradiction_reported() { let (f, s) = fx(json!([u("a", 1000, &p2wpkh(&key("l")), "complete")]), json!({}), None, None, None); let r = scan(&f, &s).unwrap();
    assert!(!r.contradictions.is_empty()); assert_eq!(r.assessments[0].risk, Risk::Unknown); }
#[test] fn b06_unsupported_never_low() { for spk in [vec![0x6a], vec![0xff], [vec![0x5f, 0x02], vec![1, 2]].concat(), [vec![0x53, 0x28], vec![0; 40]].concat()] { let a = one(&spk, "complete", ev()); assert_eq!(a.risk, Risk::Unsupported); } }
#[test] fn b07_rejects_non_synthetic_and_duplicates() { let v = json!({"format": FIXTURE_FORMAT, "synthetic": false, "utxos": []}); assert_eq!(load_fixture(v.to_string().as_bytes()).unwrap_err(), ShieldError::NotSynthetic);
    let d = json!({"format": FIXTURE_FORMAT, "synthetic": true, "utxos": [u("a", 1, &p2wpkh(&key("m")), "none"), u("a", 2, &p2wpkh(&key("n")), "none")]}); assert!(matches!(load_fixture(d.to_string().as_bytes()), Err(ShieldError::DuplicateOutpoint(_)))); }
// ---------------- C. migration planning
fn base() -> serde_json::Value { json!([u("p1", 120_000, &p2pk(&key("p1")), "none"), u("p2", 80_000, &p2wpkh(&key("p2")), "complete"), u("p3", 50_000, &p2tr("p3"), "none")]) }
#[test] fn c01_valid_sweep_and_conservation() { let (f, s) = fx(base(), ev(), Some(p2wpkh(&key("dest"))), None, None); let p = plan(&f, &s, 5).unwrap();
    assert!(p.conservation_holds && p.dry_run && !p.is_transaction); assert_eq!(p.destination_amount_sat + p.estimated_fee_sat, p.total_input_sat); assert_eq!(p.estimated_fee_sat, p.estimated_vsize_vb * 5); }
#[test] fn c02_known_weight_p2wpkh() { let (f, s) = fx(json!([u("w", 100_000, &p2wpkh(&key("w")), "complete")]), ev(), Some(p2wpkh(&key("wd"))), None, None); let p = plan(&f, &s, 1).unwrap(); assert_eq!((p.estimated_weight_wu, p.estimated_vsize_vb), (439, 110)); }
#[test] fn c03_partial_with_change_v3() { let ks = single(&key("chg")); let d = p2wpkh(&key("dest"));
    assert!(matches!(plan_c(base(), d.clone(), Some(100_000), json!({"script_pubkey": hex::encode(p2wsh(&ks))}), 3), Err(ShieldError::InvalidChange(_))));
    assert!(matches!(plan_c(base(), d.clone(), Some(100_000), json!({"script_pubkey": hex::encode(p2wsh(&ks)), "script": hex::encode(single(&key("other")))}), 3), Err(ShieldError::InvalidChange(m)) if m.contains("SCRIPT_COMMITMENT_MISMATCH")));
    let p = plan_c(base(), d, Some(100_000), json!({"script_pubkey": hex::encode(p2wsh(&ks)), "script": hex::encode(&ks)}), 3).unwrap();
    assert_eq!(p.outputs.len(), 2); assert!(p.change_amount_sat > 0); assert_eq!(p.destination_amount_sat, 100_000); assert_eq!(p.total_input_sat, 250_000);
    let outs: u64 = p.outputs.iter().map(|o| o.amount_sat).sum(); assert_eq!(outs + p.estimated_fee_sat, p.total_input_sat); assert_eq!(p.destination_amount_sat + p.change_amount_sat + p.estimated_fee_sat, p.total_input_sat); }
#[test] fn c04_insufficient_funds() { let (f, s) = fx(base(), ev(), Some(p2wpkh(&key("dest"))), Some(250_000), Some(p2wpkh(&key("c")))); assert!(matches!(plan(&f, &s, 1), Err(ShieldError::InsufficientFunds { .. }))); }
#[test] fn c05_fee_exceeds_value() { let (f, s) = fx(base(), ev(), Some(p2wpkh(&key("dest"))), None, None); assert!(matches!(plan(&f, &s, 1_000), Err(ShieldError::FeeExceedsValue { .. }))); }
#[test] fn c06_overflow() { let (f, s) = fx(base(), ev(), Some(p2wpkh(&key("dest"))), None, None); assert!(matches!(plan(&f, &s, u64::MAX), Err(ShieldError::Overflow(_))));
    let v = json!({"format": FIXTURE_FORMAT, "synthetic": true, "utxos": [u("o", MAX_MONEY + 1, &p2wpkh(&key("o")), "none")]}); assert!(matches!(load_fixture(v.to_string().as_bytes()), Err(ShieldError::AmountOutOfRange(_)))); }
#[test] fn c07_invalid_destinations() { for d in [p2pk(&key("x")), p2tr("x"), vec![0x6a, 0x01, 0x00], vec![0xff], [vec![0x52, 0x20], vec![0; 32]].concat(), [vec![0x53, 0x20], vec![0; 32]].concat(), [vec![0x53, 0x28], vec![0; 40]].concat(), p2wpkh(&key("p2"))] {
    let (f, s) = fx(base(), ev(), Some(d), None, None); assert!(matches!(plan(&f, &s, 1), Err(ShieldError::InvalidDestination(_)))); } }
#[test] fn c08_dust_output() { let (f, s) = fx(base(), ev(), Some(p2wpkh(&key("dest"))), Some(100), Some(p2wpkh(&key("c")))); assert!(matches!(plan(&f, &s, 1), Err(ShieldError::DustOutput { .. })));
    let (f, s) = fx(json!([u("t", 900, &p2wpkh(&key("t")), "complete")]), ev(), Some(p2wpkh(&key("dest"))), None, None); assert!(matches!(plan(&f, &s, 6), Err(ShieldError::DustOutput { .. }))); }
#[test] fn c09_invalid_change() { let (f, s) = fx(base(), ev(), Some(p2wpkh(&key("dest"))), Some(50_000), Some(p2tr("c"))); assert!(matches!(plan(&f, &s, 1), Err(ShieldError::InvalidChange(_))));
    let (f, s) = fx(base(), ev(), Some(p2wpkh(&key("dest"))), Some(50_000), None); assert!(matches!(plan(&f, &s, 1), Err(ShieldError::InvalidChange(_)))); }
#[test] fn c10_change_below_dust_dropped_to_fee() { let (f, s) = fx(base(), ev(), Some(p2wpkh(&key("dest"))), Some(249_500), Some(p2wpkh(&key("c")))); let p = plan(&f, &s, 1).unwrap(); // 1 sat/vB: change 186 < dust 294 -> dropped; expected drop 217
    assert_eq!(p.change_dropped_to_fee_sat, 217);
    assert!(p.change_dropped_to_fee_sat > 0 && p.change_amount_sat == 0); assert_eq!(p.destination_amount_sat + p.estimated_fee_sat, p.total_input_sat); }
#[test] fn c11_empty_selection_and_unsupported_input() { let (f, s) = fx(json!([u("q", 9_000, &[vec![0x52, 0x20], vec![0; 32]].concat(), "none"), u("r", 9_000, &p2sh(&single(&key("r"))), "none")]), ev(), Some(p2wpkh(&key("dest"))), None, None);
    assert_eq!(plan(&f, &s, 1).unwrap_err(), ShieldError::EmptySelection);
    let (f, s) = fx(json!([u("q", 9_000, &[vec![0x52, 0x20], vec![0; 32]].concat(), "none"), u("w", 90_000, &p2wpkh(&key("w2")), "none")]), ev(), Some(p2wpkh(&key("dest"))), None, None);
    let p = plan(&f, &s, 1).unwrap(); assert_eq!(p.selected_inputs.len(), 1); assert_eq!(p.excluded_inputs.len(), 1); }
#[test] fn c12_conservation_property_nonvacuous() { let ks = single(&key("pc")); let chg = json!({"script_pubkey": hex::encode(p2wsh(&ks)), "script": hex::encode(&ks)});
    let (mut ok, mut partial, mut rej) = (0u32, 0u32, 0u32); let mut seed: u64 = 7; for _ in 0..300 { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let a = 1_000 + (seed >> 20) % 5_000_000; let fr = (seed >> 50) % 60; let amt = if seed % 3 == 0 { Some((seed >> 8) % 4_000_000) } else { None };
    match plan_c(json!([u("pa", a, &p2wpkh(&key("pa")), "complete"), u("pb", a / 2 + 1, &p2pkh(&key("pb")), "none")]), p2wpkh(&key("pd")), amt, chg.clone(), fr) {
        Ok(p) => { ok += 1; let outs: u64 = p.outputs.iter().map(|o| o.amount_sat).sum(); assert_eq!(outs + p.estimated_fee_sat, p.total_input_sat); assert!(p.outputs.iter().all(|o| o.amount_sat >= o.dust_threshold_sat));
            if let Some(x) = amt { assert_eq!(p.destination_amount_sat, x); } if p.outputs.len() == 2 { partial += 1; assert!(p.change_amount_sat > 0); assert_eq!(p.destination_amount_sat + p.change_amount_sat + p.estimated_fee_sat, p.total_input_sat); } }
        Err(_) => rej += 1 } }
    eprintln!("c12_v3 accepted={} partial_with_change={} rejected={}", ok, partial, rej); assert!(ok >= 100, "vacuous: accepted={}", ok); assert!(partial >= 20, "too few partial plans with change: {}", partial); }
// ---------------- D. security invariants
const SRC: [&str; 2] = [include_str!("../src/lib.rs"), include_str!("../src/main.rs")];
#[test] fn d01_no_network_or_broadcast_code() { for s in SRC { for bad in ["std::net", "TcpStream", "UdpSocket", "reqwest", "hyper", "sendrawtransaction", "Command::new"] { assert!(!s.contains(bad), "{}", bad); } }
    let toml = include_str!("../Cargo.toml"); for bad in ["reqwest", "hyper", "tokio", "ureq", "curl"] { assert!(!toml.contains(bad)); } }
#[test] fn d02_cli_has_no_broadcast_or_key_options() { let exe = env!("CARGO_BIN_EXE_bqs-shield");
    for args in [vec!["broadcast"], vec!["sign"], vec!["scan", "--privkey", "x"], vec!["scan", "--rpc", "x"]] { let o = std::process::Command::new(exe).args(&args).output().unwrap(); assert_eq!(o.status.code(), Some(2), "{:?}", args); } }
#[test] fn d03_no_full_protection_claim() { let (f, s) = fx(base(), ev(), Some(p2wpkh(&key("dest"))), None, None); let j = serde_json::to_string(&scan(&f, &s).unwrap()).unwrap() + &serde_json::to_string(&plan(&f, &s, 2).unwrap()).unwrap();
    assert!(j.contains("No complete post-quantum protection")); for bad in ["quantum-safe", "quantum safe", "fully protected", "quantum-proof"] { assert!(!j.to_lowercase().contains(bad)); } }
#[test] fn d04_deterministic_reports() { let (f, s) = fx(base(), ev(), Some(p2wpkh(&key("dest"))), None, None); assert_eq!(serde_json::to_string(&scan(&f, &s).unwrap()).unwrap(), serde_json::to_string(&scan(&f, &s).unwrap()).unwrap());
    let exe = env!("CARGO_BIN_EXE_bqs-shield"); let p = std::env::temp_dir().join("bqs_cp7_det.json"); std::fs::write(&p, json!({"format": FIXTURE_FORMAT, "synthetic": true, "evidence": ev(), "utxos": base()}).to_string()).unwrap();
    let r = || std::process::Command::new(exe).args(["scan", "--input", p.to_str().unwrap(), "--json"]).output().unwrap().stdout; assert_eq!(r(), r()); }
#[test] fn d05_policy_check_refuses_private_material_and_xpubs() { let mut v = json!({"format": FIXTURE_FORMAT, "synthetic": true, "utxos": []});
    v["descriptors"] = json!(["wpkh(xprvSYNTHETICxNOTxAxKEYxCP7xTESTxONLY)", "wpkh([d34db33f/84h]tpubDEADBEEF/0/*)", "tr(" .to_string() + &hex::encode(&key("tr")[1..]) + ")", format!("wpkh({})", hex::encode(key("dup"))), format!("pkh({})", hex::encode(key("dup"))), "raw(00)".to_string()]);
    let (f, s) = load_fixture(v.to_string().as_bytes()).unwrap(); let r = policy_check(&f, &s).unwrap(); let j = serde_json::to_string(&r).unwrap();
    for c in ["PRIVATE_MATERIAL_REJECTED", "XPUB_OR_DERIVATION_NOT_ACCEPTED", "TAPROOT_OUTPUT_KEY_EXPOSED", "REUSED_PUBKEY", "UNKNOWN_DESCRIPTOR_SEMANTICS"] { assert!(j.contains(c), "{}", c); }
    assert!(!j.contains("xprvSYNTH") && !j.contains("tpubDEAD")); }
#[test] fn d06_policy_check_dataset_findings() { let k = key("pp"); let (f, s) = fx(json!([u("a", 1000, &p2wpkh(&k), "complete"), u("b", 2000, &p2wpkh(&k), "complete"), u("c", 3000, &p2tr("c"), "none")]), json!({"source": "s", "revealed_scripts": []}), Some(p2tr("bad")), None, None);
    let j = serde_json::to_string(&policy_check(&f, &s).unwrap()).unwrap(); for c in ["REUSED_DESTINATION", "REUSED_PUBKEY", "TAPROOT_OUTPUT_KEY_EXPOSED", "UNSUPPORTED_DESTINATION_POLICY"] { assert!(j.contains(c), "{}", c); } }
