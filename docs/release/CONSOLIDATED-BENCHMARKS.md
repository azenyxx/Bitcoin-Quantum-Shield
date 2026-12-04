# Consolidated Benchmarks

Labels:
- **[M]** MEASURED in CP8E (fresh build, this environment);
- **[HM]** HISTORICAL MEASUREMENT (checkpoint evidence);
- **[MD]** MATHEMATICALLY DERIVED;
- **[E]** ESTIMATED;
- **[H]** HYPOTHETICAL.

All figures are isolated component or harness benchmarks, **not full-node benchmarks**. Owner computation is separate from miner fees.

| Item | Value | Label / source |
|---|---|---|
| SLH-DSA-SHA2-256s keygen | median 37.94 ms (p95 38.55, n = 5) | [HM] cp5_bench_raw.txt |
| Sign (owner cost) | median 594.7 ms (p95 738.8, n = 5) | [HM] cp5_bench_raw.txt |
| Verify (Rust) | median 0.666 ms (p95 0.797, n = 60) | [HM] cp5_bench_raw.txt |
| Verify per input, shared context, k = 1…16 | 0.599 – 0.621 ms | [M] cp8e/reg_cp8a.txt |
| Context creation (cold, k = 16 inputs) | 0.269 ms | [M] cp8e/reg_cp8a.txt |
| Proof depth 32 / depth 33 / malformed control | 0.627 ms / rejected < 0.001 ms / < 0.001 ms | [M] |
| Core-harness verification (C++) | ≈ 0.66–0.84 ms per input; Schnorr (k256) 0.045 ms | [HM] CP6/CP8A reports (harness not re-run in CP8E) |
| Memory | VmHWM 2.8 MB (harness process) | [HM] |
| pk / sig sizes | 64 B / 29,792 B | [MD] (FIPS 205 Alg. 20) / [M] |
| Witness per input | 29,792 + 68 + (1 + 40·k) B; ≤ 33,000 B cap (experimental) | [MD] |
| 320 spend size | 7,591 vB | [HM] CP6/CP8A |
| Weight cost | ≈ 24 ns/WU vs Schnorr ≈ 196 ns/WU | [HM]/[E] heuristic |
| Block-resource bound | ≈ 132 PQ inputs × 0.8 ms ≈ 0.1 s single-core per block, plus ≈ 4 MB of context bytes | [E]. **No network-wide DoS safety claimed** |
| Shield scan / plan | see the table below (CP7) | [HM] |
| PQB comparison | PQB lock/spend opcode-accounted on mainnet data (CP2); QSEC = SEC/2 conditional | [HM] research/baseline |

CP7 Shield scan/plan timings [HM]:

| n | scan (ms) | plan (ms) |
|---|---|---|
| 10 | 0.03 | 0.04 |
| 100 | 0.29 | 0.43 |
| 1,000 | 2.36 | 4.79 |
| 10,000 | 35.4 | 68.2 |
