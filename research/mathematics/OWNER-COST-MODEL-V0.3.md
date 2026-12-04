# Owner cost model v0.3: sequential renewal (corrects F-16)
## Model [MATHEMATICALLY DERIVED under A2]
One attempt goes: pin (search over tx fields) → rounds 1..r (search over selections and menu entries).
- Each candidate test succeeds independently with probability p = 2^-45.4259.
- Pin cost T0 ~ Geometric(p), mean 1/p.
- Round k has a finite space S_k = C(n_k, t_k)·m_k·K_k tests. Success within it: π_k = 1 − (1−p)^S_k ≈ 1 − e^−ρ_k, where ρ_k = S_k·p.
- Exact search cost per round: E[min(Geom(p), S_k)] = π_k/p. That is a truncated geometric; early termination on success is included.
- If any round's space is exhausted, the whole attempt is discarded and a new tx is needed (all digests change). That discarded work is counted.
- Renewal-reward (Wald): **E[tests] = (1/p)·(1 + Σ_k Π_{j≤k} π_j) / Π_k π_k.**
- Digests: E[digests] = (1/p)·(1/(m_0K_0) + Σ_k Π_{j<k}π_j·π_k/(m_kK_k)) / Π_k π_k. EC scalar multiplications = digests; point additions ≈ tests.
- Percentiles: Monte Carlo of the exact process (pin ~ Exp; success | ρ ~ truncated Exp; fail costs ρ; restart), N=100k, seed 12345.

## Results (`reference/python/family_bound_v3.py`)
| Case | CP2 formula | v3 expectation | MC (p50 / p95 / p99) |
|---|---|---|---|
| PQB (t=8,9; n=109; mK=192,64; pin 72) | 2^47.45 (reported) | **2^47.198** tests, 2^40.78 digests, P(attempt succeeds) = 0.740 | mean 2^47.193; 2^46.88 / 2^48.49 / 2^49.03 |
| 3R t=5,5,5 n=272 | 2^59.20 | 2^59.09 | n/a (restarts dominate) |
| 3R t=5,5,5 n=178 (256-bit) | 2^68.44 | 2^68.43 | n/a |
| 5R compact n=154 (256-bit, hyp.) | 2^65.11 | 2^64.45 | n/a |

The v3 expectation and MC agree to 0.005 bits on PQB [EXPERIMENTALLY VERIFIED: simulation of the model, not of a GPU].

## Hardware units (ESTIMATED)
5.5·10^9 tests/s per RTX 4090 (midpoint of upstream's 4.7–6.4·10^9 [UPSTREAM CLAIM]) and $0.375/GPU-h (implied by upstream's $3 / 8 GPU-h).
PQB ≈ **$3.06**. The ≤$5 target allows ≤ 1.63× baseline; the ≤$1 target allows ≤ 0.33×.

**Caveat (HEURISTIC):** per-digest legacy sighash cost scales with script size (≈ (bytes+100)/64 SHA-256 compressions). A 10 kB script roughly doubles PQB's per-digest hashing. Digest work is comparable in size to the test work (2^40.8 × ~150 vs 2^47.2 × ~2 compressions), so wall time for ~10 kB configurations may be up to ~1.5× the test-count estimate. Not measured (CP4).

## Setup (locking) cost
n·r SHA-256 + (r+1)·K EC scalar mults ≤ 2^13 for every PQB-family configuration [MATHEMATICALLY DERIVED]. The H05-DHS variant (hash-to-DER secrets) instead costs n·2^45.4 at setup.
