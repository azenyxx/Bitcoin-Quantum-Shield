//! E04: the Rust records against the supplied JSON register (immutable
//! reference, shipped unchanged at the delta root). No JSON dependency is
//! available, so this is a deterministic extraction tied to the register's
//! fixed layout, not a general JSON parser. The build tooling cross-checks
//! the same fields with Python's json module.
use bqs_assurance::{canonical_register, ObligationKind, ObligationStatus, Register};
use std::collections::BTreeMap;

const REGISTER: &str = include_str!("../../../CANONICAL-ASSURANCE-REGISTER.json");

struct Ref {
    kind: String,
    open: bool,
    deps: Vec<String>,
}

/// Obligation records: every `"kind": "` value with the nearest preceding `"id"`.
fn reference(json: &str) -> Vec<(String, Ref)> {
    let mut out = Vec::new();
    for (k, _) in json.match_indices("\"kind\": \"") {
        let head = &json[..k];
        let i = head.rfind("\"id\": \"").expect("id before kind") + 7;
        let id = head[i..].split('"').next().unwrap().to_string();
        let body = &json[k..];
        let end = body.find("\"closed\": ").expect("closed field");
        let rec = &body[..end];
        let kind = rec[9..].split('"').next().unwrap().to_string();
        let open =
            rec.contains("\"status\": \"OPEN") && body[end..].starts_with("\"closed\": false");
        let d0 = rec.find("\"depends_on\": [").expect("depends_on") + 15;
        let d1 = rec[d0..].find(']').unwrap();
        let mut deps: Vec<String> = rec[d0..d0 + d1]
            .split('"')
            .skip(1)
            .step_by(2)
            .map(String::from)
            .collect();
        deps.sort();
        out.push((id, Ref { kind, open, deps }));
    }
    out
}

fn kind_name(k: ObligationKind) -> &'static str {
    match k {
        ObligationKind::Specification => "specification",
        ObligationKind::Decision => "decision",
        ObligationKind::Proof => "proof",
        ObligationKind::ImplementationLayer => "implementation layer",
    }
}

fn issues(json: &str, r: &Register) -> Vec<String> {
    let refs = reference(json);
    let mut out = Vec::new();
    let mut rc: BTreeMap<&str, usize> = BTreeMap::new();
    for o in &r.obligations {
        *rc.entry(o.id.as_str()).or_default() += 1;
    }
    let mut jc: BTreeMap<&str, &Ref> = BTreeMap::new();
    for (id, x) in &refs {
        if jc.insert(id.as_str(), x).is_some() {
            out.push(format!("DuplicateInRegister({id})"));
        }
    }
    for (id, n) in &rc {
        if *n > 1 {
            out.push(format!("Duplicate({id})"));
        }
        if !jc.contains_key(id) {
            out.push(format!("Unexpected({id})"));
        }
    }
    for (id, x) in &jc {
        let Some(o) = r.obligations.iter().find(|o| o.id == *id) else {
            out.push(format!("Missing({id})"));
            continue;
        };
        if kind_name(o.kind) != x.kind {
            out.push(format!("KindInconsistent({id})"));
        }
        if (o.status == ObligationStatus::Open) != x.open {
            out.push(format!("StatusInconsistent({id})"));
        }
        let mut d = o.depends_on.clone();
        d.sort();
        if d != x.deps {
            out.push(format!("DependencyInconsistent({id})"));
        }
    }
    out.sort();
    out
}

#[test]
fn rust_records_match_supplied_register() {
    assert_eq!(reference(REGISTER).len(), 11);
    assert_eq!(
        issues(REGISTER, &canonical_register()),
        Vec::<String>::new()
    );
}

#[test]
fn register_inconsistencies_are_detected() {
    let mut r = canonical_register();
    r.obligations.retain(|o| o.id != "AUD2-CN");
    let c1 = r
        .obligations
        .iter()
        .find(|o| o.id == "AUD2-C1")
        .unwrap()
        .clone();
    r.obligations.push(c1);
    let mut extra = r.obligations[0].clone();
    extra.id = "AUD2-NEW".into();
    r.obligations.push(extra);
    for o in r.obligations.iter_mut() {
        if o.id == "AUD2-HIST" {
            o.status = ObligationStatus::Closed;
        }
        if o.id == "AUD2-WIN" {
            o.depends_on.push("AUD2-NEW".into());
        }
    }
    assert_eq!(
        issues(REGISTER, &r),
        vec![
            "DependencyInconsistent(AUD2-WIN)",
            "Duplicate(AUD2-C1)",
            "Missing(AUD2-CN)",
            "StatusInconsistent(AUD2-HIST)",
            "Unexpected(AUD2-NEW)"
        ]
    );
    let altered = REGISTER.replacen("\"status\": \"OPEN", "\"status\": \"CLOSED", 1);
    assert_eq!(
        issues(&altered, &canonical_register()),
        vec!["StatusInconsistent(C2-INST)"]
    );
}
