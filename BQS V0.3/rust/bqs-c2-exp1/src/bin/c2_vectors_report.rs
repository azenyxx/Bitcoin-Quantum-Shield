//! Prints the per-record classification of a BQS-C2-VEC/1 file. Exit 1 on any FAIL, 2 on read errors.
use bqs_c2_exp1::vectors::{Outcome, evaluate, read};
use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: c2_vectors_report FILE");
        return ExitCode::from(2);
    };
    let recs = match std::fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|t| read(&t).map_err(|e| e.to_string()))
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{path}: {e}");
            return ExitCode::from(2);
        }
    };
    let v = evaluate(&recs);
    for x in &v {
        println!("{:?} {} {}: {}", x.outcome, x.kind, x.id, x.note);
    }
    let pass = v.iter().filter(|x| x.outcome == Outcome::Pass).count();
    println!(
        "SUMMARY records={} pass={} fail={}",
        v.len(),
        pass,
        v.len() - pass
    );
    if pass == v.len() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
