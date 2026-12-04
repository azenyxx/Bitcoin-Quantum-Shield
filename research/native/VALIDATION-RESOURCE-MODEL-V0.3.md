# Validation Resource Model v0.3 (CP8A)

## 1. Operation counts on the actual combined path (EXPERIMENTALLY VERIFIED, k = 1, 2, 4, 8, 16)
| Path | Core serialize | Rust tx parse | parse bytes (k=16) | SHA-512 txctx | SLH-DSA verify |
|---|---|---|---|---|---|
| CP6 legacy (per-input FFI) | k | k | 7,667,872 | k | k |
| CP8A shared context | **1** | **1** | **479,242** | **1** | k |

## 2. Complexity (STATIC SOURCE REVIEW + MATHEMATICALLY DERIVED)
Let M = |tx| + |spent| and k = the number of native inputs.
- **Legacy work:** Θ(k·M + k·C_verify). Each native input carries at least ~29.9 KB of witness, so M = Θ(k) and the legacy path is Θ(k²) in bytes.
- **CP8A work:** Θ(M) to prepare (one serialization, one parse, one SHA-512 over the txctx serialization), plus k·(C_verify + O(depth·H320) + O(|leaf|)). That is **O(M + k·C_verify)**.

Linearity is established from the counters and the source, not from timing alone.

## 3. Measurements (HEURISTIC timing; single core; 2-vCPU VM; RustCrypto slh-dsa 0.1.0, unaudited)
- Per-input SLH-DSA-SHA2-256s verification is about 0.75–0.87 ms. Invalid signatures cost about the same (0.75–0.85 ms), so attacker-supplied invalid signatures are not cheaper to reject.
- Cold context preparation: 0.019 ms (k=1) to 0.311 ms (k=16).
- Maximum proof depth 32 verifies in about 0.82 ms. Depth 33 is rejected before any signature work (< 0.001 ms). A malformed control block is rejected in < 0.001 ms.
- At k ≤ 16, end-to-end timings for the legacy and context paths differ only slightly, because the signature verification C_verify dominates. The quadratic term grows with k (see §2).

## 4. Per-block bound (MATHEMATICALLY DERIVED from weight; timing HEURISTIC)
- One BQS-320 input weighs about 30,089 WU (k=16 transaction: 481,426 WU / 16).
- MAX_BLOCK_WEIGHT is 4,000,000, so at most about 132 native inputs fit in a block.
- That is about 132 × 0.8 ms ≈ 0.1 s of single-core PQ verification per block, plus about 4 MB of total context bytes.
- A standard-policy transaction (400,000 WU) holds at most about 13 native inputs.

## 5. Not established (F-56 OPEN)
- No network-wide safe validation budget is claimed. A single CPU benchmark is insufficient.
- Still unmodelled:
  - interaction with conventional sigop/script budgets
  - script-cache behaviour
  - parallel check-queue scaling
  - cache memory under adversarial mempools
  - low-end hardware
