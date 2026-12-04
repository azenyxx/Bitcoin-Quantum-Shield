//! bqs-shield CLI — RESEARCH PROTOTYPE. Offline only: no network code, no broadcast command, no private-key input.
use bqs_shield::*;
use std::time::Instant;
const USAGE: &str = "usage: bqs-shield info | scan --input <fixture.json> [--json] | plan --input <fixture.json> --fee-rate <sat/vB integer> [--json] | policy-check --input <fixture.json> [--json] | bench | make-fixtures <dir> | make-scenarios <dir> (synthetic)";
fn fail(code: i32, msg: &str) -> ! { eprintln!("{}", msg); std::process::exit(code) }
fn err_json(e: &ShieldError) -> String { serde_json::to_string_pretty(&serde_json::json!({"format": "bqs-shield-error/v1", "error_code": e.code(), "error": e})).unwrap() }
fn arg(a: &[String], k: &str) -> Option<String> { a.iter().position(|x| x == k).and_then(|i| a.get(i + 1).cloned()) }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let allowed = ["--input", "--fee-rate", "--json"];
    for (i, x) in a.iter().enumerate().skip(2) { if x.starts_with("--") && !allowed.contains(&x.as_str()) { fail(2, &format!("unknown option {} (no key/network/broadcast options exist)\n{}", x, USAGE)); } let _ = i; }
    let json = a.iter().any(|x| x == "--json");
    let load = || -> (Fixture, String) { let p = arg(&a, "--input").unwrap_or_else(|| fail(2, USAGE));
        match std::fs::metadata(&p) { Ok(m) if m.len() > MAX_INPUT_BYTES as u64 => { println!("{}", err_json(&ShieldError::InputTooLarge { what: "input file".into(), limit: MAX_INPUT_BYTES as u64 })); std::process::exit(3) } Err(e) => fail(3, &format!("cannot stat input: {:?}", e.kind())), _ => {} }
        let b = std::fs::read(&p).unwrap_or_else(|e| fail(3, &format!("cannot read input file ({:?})", e.kind())));
        match load_fixture(&b) { Ok(x) => x, Err(e) => { println!("{}", err_json(&e)); std::process::exit(3) } } };
    match a.get(1).map(|s| s.as_str()) {
        Some("info") => println!("bqs-shield {} — BQS-001 CP7 research prototype\nformats: {} / {} / {} / {}\noffline only; commands: scan, plan (dry-run estimate), policy-check; no signing, no broadcasting, no private keys\n{}",
                                 env!("CARGO_PKG_VERSION"), FIXTURE_FORMAT, REPORT_FORMAT, PLAN_FORMAT, POLICY_FORMAT, WARNING),
        Some("scan") => { let (f, h) = load(); match scan(&f, &h) { Ok(r) => { if json { println!("{}", serde_json::to_string_pretty(&r).unwrap()) } else {
            println!("BQS Shield scan (synthetic) input_sha256={}\n{}", h, WARNING); for x in &r.assessments { println!("  {} {:>14} sat {:?} exposure={:?} risk={:?} confidence={:?} eligibility={:?}", x.outpoint, x.amount_sat, x.script_type, x.exposure, x.risk, x.confidence, x.migration_eligibility); }
            println!("summary: {:?}", r.summary_count); for c in &r.contradictions { println!("CONTRADICTION: {}", c); } } }
            Err(e) => { println!("{}", err_json(&e)); std::process::exit(3) } } }
        Some("plan") => { let (f, h) = load(); let fr: u64 = arg(&a, "--fee-rate").and_then(|x| x.parse().ok()).unwrap_or_else(|| fail(2, "--fee-rate <integer sat/vB> required"));
            match plan(&f, &h, fr) { Ok(p) => { if json { println!("{}", serde_json::to_string_pretty(&p).unwrap()) } else {
                println!("BQS Shield DRY-RUN migration estimate (NOT a transaction)\n{}\ninputs={} total={} sat weight={} WU vsize={} vB fee={} sat destination={} sat change={} sat dropped_to_fee={} sat conservation={}",
                         WARNING, p.selected_inputs.len(), p.total_input_sat, p.estimated_weight_wu, p.estimated_vsize_vb, p.estimated_fee_sat, p.destination_amount_sat, p.change_amount_sat, p.change_dropped_to_fee_sat, p.conservation_holds);
                for x in &p.excluded_inputs { println!("  excluded {} ({})", x.outpoint, x.reason); } for w in &p.migration_warnings { println!("  ! {}", w); } } }
                Err(e) => { println!("{}", err_json(&e)); std::process::exit(4) } } }
        Some("policy-check") => { let (f, h) = load(); match policy_check(&f, &h) { Ok(r) => { if json { println!("{}", serde_json::to_string_pretty(&r).unwrap()) } else {
            for x in &r.findings { println!("  [{}] {} {} — {}", x.severity, x.code, x.subject, x.detail); } for l in &r.limitations { println!("  limitation: {}", l); } } }
            Err(e) => { println!("{}", err_json(&e)); std::process::exit(3) } } }
        Some("bench") => bench(),
        Some("make-scenarios") => make_scenarios(a.get(2).map(|x| x.as_str()).unwrap_or_else(|| fail(2, USAGE))),
        Some("make-fixtures") => make_fixtures(a.get(2).map(|x| x.as_str()).unwrap_or_else(|| fail(2, USAGE))),
        _ => fail(2, USAGE),
    }
}
fn bench() {
    use bqs_shield::synth::*;
    println!("BENCH env: bqs-shield v0.2, single thread, release, synthetic in-memory datasets; offline fixture benchmark (NOT a blockchain scan)");
    for n in [10usize, 100, 1_000, 10_000] {
        let mut utxos = vec![]; let mut rev = vec![]; let mut known = vec![];
        for i in 0..n {
            let k = key(&format!("b{}", i)); if i % 7 == 0 { rev.push(hex::encode(&k)); }
            let spk = match i % 7 { 0 => p2pkh(&k), 1 => p2wpkh(&k), 2 => p2tr(&format!("t{}", i)), 3 => { let s = single(&k); known.push(hex::encode(&s)); p2sh(&s) }, 4 => p2wsh(&multisig(2, &[k.clone(), key("x"), key("y")])), 5 => p2pk(&k), _ => vec![0x52, 0x20].into_iter().chain(sha256(&k)).collect() };
            utxos.push(serde_json::json!({"txid": txid(&format!("b{}", i)), "vout": (i % 3) as u32, "amount_sat": 10_000 + (i as u64 % 997) * 100, "script_pubkey": hex::encode(&spk), "history": if i % 2 == 0 {"complete"} else {"incomplete"}}));
        }
        let fx = serde_json::json!({"format": FIXTURE_FORMAT, "synthetic": true, "evidence": {"source": "synthetic-bench", "revealed_pubkeys": rev, "known_scripts": known}, "utxos": utxos,
            "destination": {"script_pubkey": hex::encode(p2wpkh(&key("bench-dest")))}}).to_string();
        let t0 = Instant::now(); let input: FixtureInput = serde_json::from_slice(fx.as_bytes()).unwrap(); let tp = t0.elapsed().as_secs_f64() * 1e3;
        let t0 = Instant::now(); let f = Fixture::validate(input).unwrap(); let tv = t0.elapsed().as_secs_f64() * 1e3; let h = hex::encode(sha256(fx.as_bytes()));
        let t0 = Instant::now(); let r = scan(&f, &h).unwrap(); let ts = t0.elapsed().as_secs_f64() * 1e3;
        let t0 = Instant::now(); let j1 = serde_json::to_string(&r).unwrap(); let tj = t0.elapsed().as_secs_f64() * 1e3;
        let j2 = serde_json::to_string(&scan(&f, &h).unwrap()).unwrap();
        let t0 = Instant::now(); let p = plan(&f, &h, 5); let tpl = t0.elapsed().as_secs_f64() * 1e3;
        let ps = match &p { Ok(x) => format!("READY {} in / {} WU", x.selected_inputs.len(), x.estimated_weight_wu), Err(ShieldError::PlanOverweight { weight_wu, limit_wu }) => format!("REJECTED PLAN_OVERWEIGHT {} WU > {} WU", weight_wu, limit_wu), Err(e) => e.code().to_string() };
        println!("BENCH n={:>5} json_parse_ms={:.2} validate+exposure_index_ms={:.2} scan(risk)_ms={:.2} plan_ms={:.2} report_json_ms={:.2} report_bytes={} deterministic={} plan={}", n, tp, tv, ts, tpl, tj, j1.len(), j1 == j2, ps);
    }
    println!("BENCH historical_retrieval: NOT APPLICABLE (offline fixtures only; no chain/RPC retrieval implemented)");
    if let Ok(s) = std::fs::read_to_string("/proc/self/status") { for l in s.lines() { if l.starts_with("VmHWM") { println!("BENCH {}", l.replace('\t', " ")); } } }
}
/// v0.2 example fixtures (valid synthetic keys) and CP8C differential scenarios (written in the v1 schema so the v0.1 binary can read them).
fn make_scenarios(d: &str) {
    use bqs_shield::synth::*; use serde_json::json;
    let u = |l: &str, amt: u64, spk: Vec<u8>, h: &str| json!({"txid": txid(l), "vout": 0, "amount_sat": amt, "script_pubkey": hex::encode(spk), "history": h});
    let base = |utxos: serde_json::Value, ev: serde_json::Value| json!({"format": FIXTURE_FORMAT_V1, "synthetic": true, "evidence": ev, "utxos": utxos});
    let w = |name: &str, v: serde_json::Value| std::fs::write(format!("{}/{}.json", d, name), serde_json::to_string_pretty(&v).unwrap()).unwrap();
    let k = |l: &str| key(&format!("cp8c-scn-{}", l)); let src = || json!({"source": "synthetic-cp8c"});
    w("s01_revealed_script_cross_type", base(json!([u("s01", 100_000, p2wpkh(&k("a")), "complete")]), json!({"source": "synthetic-cp8c", "revealed_scripts": [hex::encode(single(&k("a")))]})));
    w("s02_cross_encoding", base(json!([u("s02", 100_000, p2pkh(&uncompressed(&k("b"))), "complete")]), json!({"source": "synthetic-cp8c", "revealed_pubkeys": [hex::encode(k("b"))]})));
    w("s03_xonly_negation", base(json!([u("s03a", 100_000, p2tr_x(&xonly(&k("c"))), "complete"), u("s03b", 100_000, p2wpkh(&negated(&k("c"))), "complete")]), src()));
    w("s04_invalid_point", base(json!([u("s04", 100_000, p2wpkh(&k("d")), "complete")]), json!({"source": "synthetic-cp8c", "revealed_pubkeys": [hex::encode(invalid_key("s04"))]})));
    w("s05_known_private_script", base(json!([u("s05a", 100_000, p2wsh(&single(&k("e"))), "complete"), u("s05b", 100_000, p2wpkh(&k("e")), "complete")]), json!({"source": "synthetic-cp8c", "known_scripts": [hex::encode(single(&k("e")))]})));
    let ms = multisig(2, &[k("f1"), k("f2"), k("f3")]);
    w("s06_multisig_partial", base(json!([u("s06", 100_000, p2wsh(&ms), "complete")]), json!({"source": "synthetic-cp8c", "known_scripts": [hex::encode(&ms)], "revealed_pubkeys": [hex::encode(k("f1"))]})));
    let one = || base(json!([u("s07", 200_000, p2wpkh(&k("g")), "complete")]), src());
    let mut v = one(); v["destination"] = json!({"script_pubkey": hex::encode(p2wsh(&single(&k("g2"))))}); w("s07_p2wsh_destination_no_script", v);
    let mut v = one(); v["destination"] = json!({"script_pubkey": hex::encode(p2wsh(&single(&k("g2")))), "script": hex::encode(single(&k("g3")))}); w("s08_commitment_mismatch", v);
    let mut v = one(); v["destination"] = json!({"script_pubkey": hex::encode(p2wpkh(&k("i"))), "amount_sat": 50_000}); v["change"] = json!({"script_pubkey": hex::encode(p2pkh(&k("i")))}); w("s09_dest_change_key_reuse", v);
    let mut v = base(json!([u("s10", 100_000, p2pkh(&uncompressed(&k("j"))), "complete")]), src()); v["destination"] = json!({"script_pubkey": hex::encode(p2wpkh(&k("j2")))}); w("s10_uncompressed_p2pkh_weight", v);
    let mut v = base(json!([u("s11a", 1_500_000_000_000_000, p2wpkh(&k("l1")), "complete"), u("s11b", 1_500_000_000_000_000, p2wpkh(&k("l2")), "complete")]), src()); v["destination"] = json!({"script_pubkey": hex::encode(p2wpkh(&k("l3")))}); w("s11_aggregate_above_max_money", v);
    let us: Vec<_> = (0..1500).map(|i| u(&format!("s12-{}", i), 10_000, p2wpkh(&k(&format!("m{}", i))), "complete")).collect();
    let mut v = base(json!(us), src()); v["destination"] = json!({"script_pubkey": hex::encode(p2wpkh(&k("md")))}); w("s12_overweight_plan", v);
    let mut b = serde_json::to_vec(&base(json!([u("s13", 1000, p2wpkh(&k("n")), "complete")]), src())).unwrap(); b.resize(MAX_INPUT_BYTES + 1, b' '); std::fs::write(format!("{}/s13_oversized_json.json", d), b).unwrap();
    std::fs::write(format!("{}/s14_schema_error_echo.json", d), format!(r#"{{"format":"{}","synthetic":true,"utxos":[{{"txid":"{}","vout":0,"amount_sat":"SECRETSYNTH{}","script_pubkey":"00"}}]}}"#, FIXTURE_FORMAT_V1, txid("s14"), "K".repeat(40))).unwrap();
    let mut v = base(json!([]), src()); v["descriptors"] = json!([format!("pkh(5{})", "K".repeat(50))]); w("s15_wif_shaped_descriptor", v);
    let mut v = base(json!([u("s16", 100_000, p2wpkh(&k("o")), "complete")]), src()); v["destination"] = json!({"script_pubkey": hex::encode(p2wsh(&[0x51])), "script": "51"}); w("s16_unconditional_inner_script", v);
    // CP8D-B scenarios s17..s21 (v1 schema; readable by the v0.2 baseline)
    let ks16: Vec<Vec<u8>> = (0..16).map(|i| k(&format!("p{}", i))).collect(); let ms16 = multisig(16, &ks16);
    let mut v = one(); v["destination"] = json!({"script_pubkey": hex::encode(p2sh(&ms16)), "script": hex::encode(&ms16)}); w("s17_p2sh_16of16_over_520", v);
    let ws = single(&uncompressed(&k("q"))); let mut v = one(); v["destination"] = json!({"script_pubkey": hex::encode(p2wsh(&ws)), "script": hex::encode(&ws)}); w("s18_p2wsh_uncompressed_key", v);
    let bm = multisig(1, &[k("r1"), k("r2")]); w("s19_bare_multisig_key_reuse", base(json!([u("s19a", 50_000, bm, "complete"), u("s19b", 100_000, p2wpkh(&k("r1")), "complete")]), src()));
    let mut ev20 = src(); ev20["source"] = json!("SECRETSYNTH-private-note"); w("s20_source_privacy", base(json!([u("s20", 100_000, p2wpkh(&k("s")), "complete")]), ev20));
    let un = [vec![0x21], k("t"), vec![0xad, 0x51]].concat(); w("s21_unrecognized_revealed_script", base(json!([u("s21", 100_000, p2wpkh(&k("t")), "complete")]), json!({"source": "synthetic-cp8c", "revealed_scripts": [hex::encode(&un)]})));
    println!("wrote CP8C differential scenarios s01..s21 to {} (SYNTHETIC)", d);
}
/// Writes deterministic SYNTHETIC example fixtures (label-derived key-shaped bytes; not real keys; never fund).
fn make_fixtures(d: &str) {
    use bqs_shield::synth::*; use serde_json::json;
    let k = |l: &str| key(l);
    let u = |l: &str, amt: u64, spk: Vec<u8>, h: &str| json!({"txid": txid(l), "vout": 0, "amount_sat": amt, "script_pubkey": hex::encode(spk), "history": h});
    let ms = multisig(2, &[k("ms1"), k("ms2"), k("ms3")]); let sk = single(&k("sk")); let wr = wrapped_wpkh(&k("wr"));
    let cls = json!({"format": FIXTURE_FORMAT, "synthetic": true,
        "evidence": {"source": "synthetic-cp7-example", "revealed_pubkeys": [hex::encode(k("exp-pkh")), hex::encode(k("ms1"))], "revealed_scripts": [], "known_scripts": [hex::encode(&ms), hex::encode(&sk), hex::encode(&wr)]},
        "utxos": [u("p2pk", 100_000, p2pk(&k("p2pk")), "none"), u("p2pkh-exposed", 200_000, p2pkh(&k("exp-pkh")), "complete"), u("p2pkh-incomplete", 150_000, p2pkh(&k("inc")), "incomplete"),
                  u("p2wpkh-crosstype", 120_000, p2wpkh(&k("p2pk")), "complete"), u("p2wpkh-fresh", 300_000, p2wpkh(&k("fresh")), "complete"), u("p2sh-known-single", 90_000, p2sh(&sk), "complete"),
                  u("p2sh-wrapped-wpkh", 80_000, p2sh(&wr), "complete"), u("p2sh-unknown", 70_000, p2sh(&single(&k("unk"))), "complete"), u("p2wsh-2of3-one-key-exposed", 500_000, p2wsh(&ms), "complete"),
                  u("p2wsh-unknown", 60_000, p2wsh(&single(&k("unk2"))), "incomplete"), u("p2tr", 400_000, p2tr("tr"), "complete"), u("witness-v2", 10_000, [vec![0x52, 0x20], vec![1; 32]].concat(), "none"),
                  u("bqs-native-x-v3-32", 10_000, [vec![0x53, 0x20], vec![2; 32]].concat(), "none"), u("bqs-native-x-v3-40", 10_000, [vec![0x53, 0x28], vec![3; 40]].concat(), "none"),
                  u("op-return", 0, vec![0x6a, 0x01, 0x00], "none"), u("nonstandard", 5_000, vec![0xff, 0x01], "none")],
        "destination": {"script_pubkey": hex::encode(p2wpkh(&k("cp7-example-destination")))},
        "descriptors": [format!("wpkh({})", hex::encode(k("fresh"))), format!("tr({})", hex::encode(&k("trd")[1..])), "wpkh([deadbeef/84h/0h/0h]xpub-SYNTHETIC/0/*)".to_string()]});
    let mig = json!({"format": FIXTURE_FORMAT, "synthetic": true, "evidence": {"source": "synthetic-cp7-example", "known_scripts": [hex::encode(&sk)]},
        "utxos": [u("m-p2pk", 100_000, p2pk(&k("m1")), "none"), u("m-p2wpkh", 300_000, p2wpkh(&k("m2")), "complete"), u("m-p2tr", 400_000, p2tr("m3"), "complete"),
                  u("m-p2sh-single", 90_000, p2sh(&sk), "complete"), u("m-witness-v2", 10_000, [vec![0x52, 0x20], vec![1; 32]].concat(), "none")],
        "destination": {"script_pubkey": hex::encode(p2wpkh(&k("cp7-migration-destination"))), "amount_sat": 500_000},
        "change": {"script_pubkey": hex::encode(p2wsh(&single(&k("cp7-migration-change")))), "script": hex::encode(single(&k("cp7-migration-change")))}});
    std::fs::write(format!("{}/classification.json", d), serde_json::to_string_pretty(&cls).unwrap()).unwrap();
    std::fs::write(format!("{}/migration.json", d), serde_json::to_string_pretty(&mig).unwrap()).unwrap();
    println!("wrote {}/classification.json and {}/migration.json (SYNTHETIC)", d, d);
}
