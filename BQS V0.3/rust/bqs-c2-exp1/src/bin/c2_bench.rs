//! Scoped measurement of offline public verification over the three synthetic fixture witnesses.
//! Initialization (rank table) is timed separately from repeated verification. Not a security benchmark.
use bqs_c2_exp1::codec::Codec;
use bqs_c2_exp1::vectors::{context_of, decode_hex, read};
use bqs_c2_exp1::verify::verify;
use std::process::ExitCode;
use std::time::Instant;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (Some(path), Some(samples)) = (
        args.next(),
        args.next().and_then(|s| s.parse::<usize>().ok()),
    ) else {
        eprintln!("usage: c2_bench FILE SAMPLES_PER_WITNESS");
        return ExitCode::from(2);
    };
    let t0 = Instant::now();
    let codec = Codec::global();
    let init_ms = t0.elapsed().as_secs_f64() * 1e3;
    let Ok(recs) = std::fs::read_to_string(&path)
        .map_err(|_| ())
        .and_then(|t| read(&t).map_err(|_| ()))
    else {
        eprintln!("cannot read {path}");
        return ExitCode::from(2);
    };
    let mut cases = Vec::new();
    for r in recs.iter().filter(|r| r.get("kind") == Ok("witness")) {
        match (context_of(r), r.get("witness").ok().and_then(decode_hex)) {
            (Ok(c), Some(w)) => cases.push((c, w)),
            _ => return ExitCode::from(2),
        }
    }
    for (c, w) in &cases {
        if verify(codec, c, w).is_err() {
            eprintln!("warm-up verification failed");
            return ExitCode::FAILURE;
        }
    }
    let mut ms = Vec::with_capacity(samples * cases.len());
    for _ in 0..samples {
        for (c, w) in &cases {
            let t = Instant::now();
            if verify(codec, c, w).is_err() {
                return ExitCode::FAILURE;
            }
            ms.push(t.elapsed().as_secs_f64() * 1e3);
        }
    }
    ms.sort_by(f64::total_cmp);
    let q = |p: usize| ms[(ms.len() - 1) * p / 100];
    let med = q(50);
    let mut dev: Vec<f64> = ms.iter().map(|x| (x - med).abs()).collect();
    dev.sort_by(f64::total_cmp);
    println!("INIT rank_table_ms={init_ms:.1} (one-time, includes ~105 MB allocation)");
    println!(
        "VERIFY witnesses={} samples={} median_ms={med:.3} p10_ms={:.3} p90_ms={:.3} min_ms={:.3} max_ms={:.3} mad_ms={:.3}",
        cases.len(),
        ms.len(),
        q(10),
        q(90),
        ms[0],
        ms[ms.len() - 1],
        dev[dev.len() / 2]
    );
    ExitCode::SUCCESS
}
