//! BQS CP8C Shield hardening regression suite (F-59..F-70). Synthetic fixtures only.
use bqs_shield::synth::*;
use bqs_shield::*;
use serde_json::json;
fn u(l: &str, amt: u64, spk: &[u8], h: &str) -> serde_json::Value { json!({"txid": txid(l), "vout": 0, "amount_sat": amt, "script_pubkey": hex::encode(spk), "history": h}) }
fn load(v: serde_json::Value) -> Result<(Fixture, String), ShieldError> { load_fixture(v.to_string().as_bytes()) }
fn fx(utxos: serde_json::Value, ev: serde_json::Value) -> serde_json::Value { json!({"format": FIXTURE_FORMAT, "synthetic": true, "evidence": ev, "utxos": utxos}) }
fn scan1(v: serde_json::Value) -> ScanReport { let (f, s) = load(v).unwrap(); scan(&f, &s).unwrap() }
fn plan_of(v: serde_json::Value, fr: u64) -> Result<Plan, ShieldError> { let (f, s) = load(v)?; plan(&f, &s, fr) }
fn ev() -> serde_json::Value { json!({"source": "synthetic-cp8c"}) }
fn dest(spk: &[u8]) -> serde_json::Value { json!({"script_pubkey": hex::encode(spk)}) }
fn base_in() -> serde_json::Value { json!([u("p1", 200_000, &p2wpkh(&key("in1")), "complete")]) }
fn with_dest(d: serde_json::Value) -> serde_json::Value { let mut v = fx(base_in(), ev()); v["destination"] = d; v }
fn wsize(c: usize, tag: &str) -> Result<Plan, ShieldError> { let us: Vec<_> = (0..c).map(|i| u(&format!("{}{}", tag, i), 10_000, &p2wpkh(&key(&format!("{}{}", tag, i))), "complete")).collect(); let mut v = fx(json!(us), ev()); v["destination"] = dest(&p2wpkh(&key(&format!("{}-d", tag)))); plan_of(v, 1) }
// ---------------- F-59
#[test] fn f59_key_revealed_in_script_reused_in_other_type() { let k = key("f59a"); let r = scan1(fx(json!([u("a", 1000, &p2wpkh(&k), "complete")]), json!({"source": "s", "revealed_scripts": [hex::encode(single(&k))]}))); let a = &r.assessments[0]; assert_eq!((a.exposure, a.risk), (Exposure::ConfirmedExposed, Risk::Critical)); assert_eq!(a.exposure_provenance, vec!["revealed_script".to_string()]); }
#[test] fn f59_compressed_uncompressed_equivalence() { let k = key("f59b"); for (rev, spk) in [(k.clone(), p2pkh(&uncompressed(&k))), (uncompressed(&k), p2wpkh(&k))] { let r = scan1(fx(json!([u("a", 1000, &spk, "complete")]), json!({"source": "s", "revealed_pubkeys": [hex::encode(&rev)]}))); assert_eq!(r.assessments[0].risk, Risk::Critical); } }
#[test] fn f59_xonly_and_negation_identity() { let k = key("f59c"); let r = scan1(fx(json!([u("a", 1000, &p2tr_x(&xonly(&k)), "complete"), u("b", 1000, &p2wpkh(&negated(&k)), "complete")]), ev())); assert_eq!(r.assessments[1].risk, Risk::Critical); assert!(r.assessments[1].evidence_notes.iter().any(|n| n.contains("CROSS_TYPE"))); }
#[test] fn f59_known_private_script_is_not_exposure() { let k = key("f59d"); let r = scan1(fx(json!([u("a", 1000, &p2wsh(&single(&k)), "complete"), u("b", 1000, &p2wpkh(&k), "complete")]), json!({"source": "s", "known_scripts": [hex::encode(single(&k))]}))); for a in &r.assessments { assert_eq!(a.risk, Risk::High); assert!(a.exposure_provenance.is_empty()); }
    let r2 = scan1(fx(json!([u("a", 1000, &p2wsh(&single(&k)), "complete")]), json!({"source": "s", "known_scripts": [hex::encode(single(&k))]}))); assert_eq!(r2.assessments[0].risk, Risk::Conditional); }
// ---------------- F-63
#[test] fn f63_point_validation() { let bad = invalid_key("f63"); assert!(parse_point(&bad).is_none());
    assert!(matches!(load(fx(json!([u("a", 1000, &p2wpkh(&key("x")), "none")]), json!({"source": "s", "revealed_pubkeys": [hex::encode(&bad)]}))), Err(ShieldError::InvalidKey(_))));
    let r = scan1(fx(json!([u("a", 1000, &p2pk(&bad), "none")]), ev())); assert_eq!((r.assessments[0].risk, r.assessments[0].migration_eligibility), (Risk::Unsupported, Eligibility::Ineligible));
    let hybrid = [vec![0x06], uncompressed(&key("h"))[1..].to_vec()].concat(); for b in [vec![0x05; 33], hybrid, key("y")[..32].to_vec(), vec![0x04; 65]] { assert!(parse_point(&b).is_none()); }
    let mut d = fx(json!([]), ev()); d["descriptors"] = json!([format!("wpkh({})", hex::encode(&bad))]); let (f, s) = load(d).unwrap(); assert!(serde_json::to_string(&policy_check(&f, &s).unwrap()).unwrap().contains("INVALID_PUBLIC_KEY")); }
// ---------------- F-67
fn ms_case(exposed: &[Vec<u8>], keys: &[Vec<u8>], m: u8) -> (Assessment, String) { let s = multisig(m, keys); let e: Vec<String> = exposed.iter().map(hex::encode).collect(); let (f, h) = load(fx(json!([u("a", 5000, &p2wsh(&s), "complete")]), json!({"source": "s", "known_scripts": [hex::encode(&s)], "revealed_pubkeys": e}))).unwrap(); (scan(&f, &h).unwrap().assessments.remove(0), serde_json::to_string(&policy_check(&f, &h).unwrap()).unwrap()) }
#[test] fn f67_multisig_semantics() { let (a, b, c) = (key("m1"), key("m2"), key("m3"));
    let (x, j) = ms_case(&[a.clone()], &[a.clone(), b.clone(), c.clone()], 2); let mi = x.multisig.clone().unwrap(); assert_eq!((x.risk, mi.exposed_slots, mi.threshold_reachable_under_a_q), (Risk::High, 1, false)); assert!(j.contains("MULTISIG_PARTIAL_EXPOSURE") && !j.contains("EXPOSED_CLASSICAL_KEY") && !j.contains("MULTISIG_THRESHOLD_EXPOSED"));
    let (x, j) = ms_case(&[a.clone(), b.clone()], &[a.clone(), b.clone(), c.clone()], 2); assert_eq!((x.risk, x.multisig.unwrap().threshold_reachable_under_a_q), (Risk::Critical, true)); assert!(j.contains("MULTISIG_THRESHOLD_EXPOSED"));
    let (x, _) = ms_case(&[a.clone()], &[a.clone(), a.clone(), c.clone()], 2); let mi = x.multisig.unwrap(); assert_eq!((x.risk, mi.exposed_slots, mi.distinct_exposed_keys, mi.duplicate_key_slots), (Risk::Critical, 2, 1, 1));
    let (x, _) = ms_case(&[], &[a.clone(), b.clone(), c.clone()], 2); assert_eq!(x.risk, Risk::Conditional); }
// ---------------- F-60
#[test] fn f60_destination_policy() { let (k, k2) = (key("d1"), key("d2"));
    let e = |d: serde_json::Value| match plan_of(with_dest(d), 2) { Err(ShieldError::InvalidDestination(m)) => m, x => panic!("unexpected {:?}", x.map(|p| p.plan_status)) };
    assert!(e(dest(&p2wsh(&single(&k)))).contains("requires the inner script"));
    assert!(e(json!({"script_pubkey": hex::encode(p2wsh(&single(&k))), "script": hex::encode(single(&k2))})).contains("SCRIPT_COMMITMENT_MISMATCH"));
    assert!(e(json!({"script_pubkey": hex::encode(p2wsh(&[0x51])), "script": "51"})).contains("unknown inner script"));
    let v3 = [vec![0x53, 0x28], vec![7; 40]].concat(); assert!(e(json!({"script_pubkey": hex::encode(p2sh(&v3)), "script": hex::encode(&v3)})).contains("experimental BQS Native"));
    let v2 = [vec![0x52, 0x20], vec![7; 32]].concat(); assert!(e(json!({"script_pubkey": hex::encode(p2sh(&v2)), "script": hex::encode(&v2)})).contains("unactivated"));
    let ok = plan_of(with_dest(json!({"script_pubkey": hex::encode(p2wsh(&single(&k))), "script": hex::encode(single(&k))})), 2).unwrap(); assert!(ok.destination_policy.policy.contains("single-key")); assert_eq!(ok.destination_policy.key_independence, INDEP_OK);
    let ok2 = plan_of(with_dest(dest(&p2wpkh(&k2))), 2).unwrap(); assert_eq!(ok2.destination_policy.key_independence, INDEP_HASH_ONLY);
    assert!(e(json!({"script_pubkey": hex::encode(p2wpkh(&k2)), "pubkey": hex::encode(&k)})).contains("SCRIPT_COMMITMENT_MISMATCH")); }
// ---------------- F-61
#[test] fn f61_destination_change_key_reuse() { let k = key("r1");
    let mk = |d: serde_json::Value, c: serde_json::Value| { let mut v = with_dest(d); v["destination"]["amount_sat"] = json!(50_000); v["change"] = c; plan_of(v, 2) };
    assert!(matches!(mk(dest(&p2wpkh(&k)), dest(&p2pkh(&k))), Err(ShieldError::InvalidChange(_))));
    assert!(matches!(mk(json!({"script_pubkey": hex::encode(p2wpkh(&k)), "pubkey": hex::encode(&k)}), json!({"script_pubkey": hex::encode(p2pkh(&uncompressed(&k))), "pubkey": hex::encode(uncompressed(&k))})), Err(ShieldError::InvalidChange(_))));
    assert!(matches!(mk(json!({"script_pubkey": hex::encode(p2wsh(&single(&k))), "script": hex::encode(single(&k))}), dest(&p2wpkh(&k))), Err(ShieldError::InvalidChange(_))));
    assert!(matches!(plan_of(with_dest(dest(&p2pkh(&key("in1")))), 2), Err(ShieldError::InvalidDestination(_))));
    assert!(mk(dest(&p2wpkh(&k)), dest(&p2wpkh(&key("r2")))).is_ok()); }
// ---------------- F-62
#[test] fn f62_conservative_weights() { let k = key("w1");
    let p = |utxos: serde_json::Value, e: serde_json::Value| { let mut v = fx(utxos, e); v["destination"] = dest(&p2wpkh(&key("wd"))); plan_of(v, 1).unwrap() };
    let known = json!({"source": "s", "known_scripts": [hex::encode(single(&k))]});
    assert_eq!(p(json!([u("a", 100_000, &p2pkh(&uncompressed(&k)), "complete")]), ev()).selected_inputs[0].est_weight_wu, (36 + 1 + 140 + 4) * 4);
    assert_eq!(p(json!([u("a", 100_000, &p2pkh(&k), "complete")]), known.clone()).selected_inputs[0].est_weight_wu, (36 + 1 + 108 + 4) * 4);
    assert_eq!(p(json!([u("a", 100_000, &p2pkh(&uncompressed(&k)), "complete")]), known.clone()).selected_inputs[0].est_weight_wu, (36 + 1 + 140 + 4) * 4);
    assert_eq!(p(json!([u("a", 100_000, &p2pkh(&k), "complete"), u("b", 100_000, &p2wpkh(&key("w2")), "complete")]), known).estimated_weight_wu, 40 + 124 + 596 + 273 + 2 + 1);
    assert_eq!(wsize(253, "cs").unwrap().estimated_weight_wu - wsize(252, "cs").unwrap().estimated_weight_wu, 273 + 8); }
// ---------------- F-64 / F-70
#[test] fn f64_standard_weight_boundary() { let a = wsize(1464, "sw").unwrap(); assert_eq!(a.estimated_weight_wu, 174 + 273 * 1464); assert!(a.estimated_weight_wu <= MAX_STANDARD_TX_WEIGHT);
    match wsize(1465, "sw") { Err(ShieldError::PlanOverweight { weight_wu, limit_wu }) => { assert_eq!(limit_wu, 400_000); assert_eq!(weight_wu, 174 + 273 * 1465); } x => panic!("expected PLAN_OVERWEIGHT, got {:?}", x.map(|p| p.estimated_weight_wu)) } }
// ---------------- F-68
#[test] fn f68_money_range_and_conservation() { let half = MAX_MONEY / 2 + 1;
    assert!(matches!(load(fx(json!([u("a", half, &p2wpkh(&key("mr1")), "none"), u("b", half, &p2wpkh(&key("mr2")), "none")]), ev())), Err(ShieldError::AmountOutOfRange(_))));
    assert!(matches!(load(fx(json!([u("a", MAX_MONEY + 1, &p2wpkh(&key("mr3")), "none")]), ev())), Err(ShieldError::AmountOutOfRange(_))));
    assert!(load(fx(json!([u("a", MAX_MONEY, &p2wpkh(&key("mr4")), "complete")]), ev())).is_ok());
    let mut v = with_dest(dest(&p2wpkh(&key("mrd")))); v["destination"]["amount_sat"] = json!(MAX_MONEY + 1); v["change"] = dest(&p2wpkh(&key("mrc"))); assert!(matches!(load(v), Err(ShieldError::AmountOutOfRange(_))));
    let mut v = with_dest(dest(&p2wpkh(&key("cd")))); v["destination"]["amount_sat"] = json!(123_457); v["change"] = dest(&p2wpkh(&key("cc"))); let p = plan_of(v, 3).unwrap();
    let outs: u64 = p.outputs.iter().map(|o| o.amount_sat).sum(); assert_eq!(outs + p.estimated_fee_sat, p.total_input_sat); assert_eq!(p.outputs.len(), 2); }
// ---------------- F-69
#[test] fn f69_bounded_input() { let small = fx(json!([u("a", 1000, &p2wpkh(&key("b1")), "none")]), ev()).to_string();
    let mut exact = small.into_bytes(); exact.resize(MAX_INPUT_BYTES, b' '); assert!(load_fixture(&exact).is_ok());
    let mut over = exact; over.push(b' '); assert!(matches!(load_fixture(&over), Err(ShieldError::InputTooLarge { .. })));
    let mut many: Vec<_> = (0..=MAX_UTXOS).map(|i| json!({"txid": format!("{:064x}", i), "vout": 0, "amount_sat": 1, "script_pubkey": format!("0014{}", "11".repeat(20))})).collect();
    assert!(matches!(load(fx(json!(many.clone()), ev())), Err(ShieldError::InputTooLarge { .. }))); many.pop(); assert!(load(fx(json!(many), ev())).is_ok());
    let ev_over: Vec<String> = (0..=MAX_EVIDENCE_ENTRIES).map(|_| "51".to_string()).collect(); assert!(matches!(load(fx(json!([]), json!({"known_scripts": ev_over}))), Err(ShieldError::InputTooLarge { .. })));
    assert!(matches!(load(fx(json!([{"txid": txid("bs"), "vout": 0, "amount_sat": 1, "script_pubkey": "51".repeat(MAX_SCRIPT_BYTES + 1)}]), ev())), Err(ShieldError::InputTooLarge { .. })));
    assert!(load(fx(json!([{"txid": txid("bs"), "vout": 0, "amount_sat": 1, "script_pubkey": "51".repeat(MAX_SCRIPT_BYTES)}]), ev())).is_ok());
    let mut d = fx(json!([]), ev()); d["descriptors"] = json!(["x".repeat(MAX_DESCRIPTOR_LEN + 1)]); assert!(matches!(load(d), Err(ShieldError::InputTooLarge { .. }))); }
// ---------------- F-65
#[test] fn f65_private_material_refused_without_echo() { let wif = format!("5{}", "K".repeat(50));
    let mut d = fx(json!([]), ev()); d["descriptors"] = json!([format!("pkh({})", wif), "wpkh(xprvSYNTHETICxNOTxAxKEY)", format!("tr(L{})", "K".repeat(51))]); let (f, s) = load(d).unwrap(); let j = serde_json::to_string(&policy_check(&f, &s).unwrap()).unwrap();
    assert_eq!(j.matches("PRIVATE_MATERIAL_REJECTED").count(), 3); assert!(!j.contains(&wif) && !j.contains("xprvSYNTH") && !j.contains("KKKKKKKKKK"));
    let bad = format!(r#"{{"format":"{}","synthetic":true,"utxos":[{{"txid":"{}","vout":0,"amount_sat":"{}","script_pubkey":"00"}}]}}"#, FIXTURE_FORMAT, txid("e"), wif);
    match load_fixture(bad.as_bytes()) { Err(e) => assert!(!serde_json::to_string(&e).unwrap().contains("KKKKKKKKKK")), Ok(_) => panic!("accepted") }
    let mut u2 = fx(json!([]), ev()); u2["unexpected_field"] = json!(wif.clone()); match load(u2) { Err(e) => assert!(!serde_json::to_string(&e).unwrap().contains("KKKKKKKKKK")), Ok(_) => panic!("accepted unknown field") }
    let mut d2 = fx(json!([]), ev()); d2["descriptors"] = json!(["sh(wsh(multi(1,aa)))", "combo(02aa)", "addr(bc1qsynthetic)"]); let (f, s) = load(d2).unwrap(); assert_eq!(serde_json::to_string(&policy_check(&f, &s).unwrap()).unwrap().matches("UNKNOWN_DESCRIPTOR_SEMANTICS").count(), 3); }
// ---------------- F-66
#[test] fn f66_public_api_gate() { let raw: FixtureInput = serde_json::from_value(json!({"format": FIXTURE_FORMAT, "synthetic": false, "utxos": []})).unwrap(); assert_eq!(Fixture::validate(raw).unwrap_err(), ShieldError::NotSynthetic);
    let raw2: FixtureInput = serde_json::from_value(json!({"format": "bqs-shield-fixture/v9", "synthetic": true, "utxos": []})).unwrap(); assert!(matches!(Fixture::validate(raw2), Err(ShieldError::InvalidFixture(_))));
    let mut v1 = fx(json!([]), ev()); v1["format"] = json!(FIXTURE_FORMAT_V1); assert!(load(v1).is_ok()); }
// ---------------- determinism / versioning
#[test] fn deterministic_versioned_json() { let (f, s) = load(with_dest(dest(&p2wpkh(&key("dd"))))).unwrap();
    let a = serde_json::to_string(&scan(&f, &s).unwrap()).unwrap(); assert_eq!(a, serde_json::to_string(&scan(&f, &s).unwrap()).unwrap()); assert!(a.contains(REPORT_FORMAT));
    let p = serde_json::to_string(&plan(&f, &s, 2).unwrap()).unwrap(); assert_eq!(p, serde_json::to_string(&plan(&f, &s, 2).unwrap()).unwrap()); assert!(p.contains(PLAN_FORMAT) && p.contains("UPPER_BOUND_ESTIMATE") && p.contains("READY_DRY_RUN_ESTIMATE"));
    let exe = env!("CARGO_BIN_EXE_bqs-shield"); let path = std::env::temp_dir().join("bqs_cp8c_det.json"); std::fs::write(&path, with_dest(dest(&p2wpkh(&key("dd")))).to_string()).unwrap();
    let r = || std::process::Command::new(exe).args(["plan", "--input", path.to_str().unwrap(), "--fee-rate", "2", "--json"]).output().unwrap().stdout; assert_eq!(r(), r()); }
