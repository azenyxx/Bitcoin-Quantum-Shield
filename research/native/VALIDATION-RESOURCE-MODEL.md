# Validation resource model (CP6; single host, single thread; NOT a network budget)
Measured on BENCH6 and the Core harness, with varied messages (6 distinct signed transactions per profile).

| Item | BQS-256-REF | BQS-320-HIGH |
|---|---|---|
| Sign (median / p95) | 581 / 668 ms | 540 / 549 ms |
| Verify valid (Rust, median / p95) | 0.793 / 1.162 ms | 0.734 / 0.811 ms |
| Verify **invalid signature** | 0.650 ms | 0.718 ms |
| Malformed-length reject | 0.3 µs | 0.7 µs |
| Message prep | 0.17 µs | 0.69 µs |
| Merkle verify, depth 0 / 8 / 32 | 0.27 / 2.10 / 7.56 µs | 0.30 / 2.62 / 10.15 µs |
| Core-integrated input verify (median per job) | ≈ 0.71–0.84 ms | ≈ 0.66–0.79 ms |
| Core-path pre-crypto rejects | — | 2–20 µs |

- Invalid signatures cost a full verification: no early exit, which matters for DoS.
- FFI + Core overhead is within measurement noise of the Rust verify time (HEURISTIC).
- **Scaling (320, k inputs):** verify ≈ 0.69–0.84 ms per input, linear.
  - BQSAM v2 recompute: 5.2 → 41.4 µs (O(k·size)); cached context: 1.3–2.9 µs (O(k)).
  - **BQSAM v1 bytes hashed by SLH-DSA grow quadratically** (253 → 26,608 B at k = 16); v2 is fixed at 138 B per input.
  - Spent-context bytes outside tx weight: 54 B per input.
  - Weight for k = 1 / 2 / 4 / 8 / 16: 30,361 / 60,432 / 120,574 / 240,858 / 481,426 WU.
- **Weight per verification:** about 0.73 ms per 30.4 kWU ≈ 24 ns/WU, against Schnorr (k256) 0.045 ms per ~230 WU ≈ 196 ns/WU. Proposed budget: one verification per native input, weight-proportional. **No safe network-wide budget is claimed** (isolated microbenchmarks only; libsecp256k1 is faster than k256).
- **Fees (arithmetic):** 320 1-in/2-out 7,591 vB, so 75,910 sat at 10 sat/vB. PQB 1,508 vB. The funding output is 42 B (vs 34 B for P2TR/P2WSH-sized programs).
- **Owner compute:** ≈ 0.54 s CPU per input (≈ $0).
- **Memory:** VmHWM 3.8 MB.
