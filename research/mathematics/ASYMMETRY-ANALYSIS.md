# H16 owner/adversary asymmetry (CP4)
## Requirement (MATHEMATICALLY DERIVED under A2)
- **Forger:** with one transaction dial, all S stage predicates must hold jointly, so SEC = Σ_i (log2 1/p − log2 m_i). QSEC = SEC/2 is the cost of a specified generic attack, **not a proven bound**.
- **Owner:** has one independent secret-gated dial per stage, so cost ≈ Σ_i 2^(log2 1/p) inflated by restarts (renewal model).
- QSEC ≥ 128 therefore needs SEC ≥ 256: **≥ 6 independently dialled stages** at log2(1/p) ≈ 45.4.
- Raising per-stage entropy raises the owner's exponent by the same amount, so it cannot substitute for stages.
- Adding checks on the *same* digest multiplies the owner's and forger's costs equally: no asymmetry.

## Where the stage budget goes (idealised-cost envelope, `reference/python/paradigm_*.py`)
Same calibrated byte, stack, op, renewal and QSEC_eff model as v3, with 256-bit commitments and multi-target accounting. All s/c below are HYPOTHETICAL.

| Per-selection s / round overhead c | Max QSEC_eff at ≤ 2× PQB owner | Owner cost for QSEC_eff ≥ 128 |
|---|---|---|
| 9 / 14 (measured, CP3) | 64.85 (also ≤ 100×) | none fits 201 ops |
| 4 / 6 | 108.27 | 2^97.3 |
| 3 / 6 | 125.41 | 2^67.3 |
| 2 / 8 | 126.62 | **2^48.81 (3.1×, ≈ $9.4 est)** |
| 2 / 6 | 126.62 | **2^48.24 (2.1×, ≈ $6.3 est)**; r=6, 200 ops, ~9,957 B script, ~4 kB scriptSig |
| 0 / 4 | 126.62 | 2^48.23; 10× budget gives 161.5 |

**Finding:** the puzzle-stack approach is **not blocked by bytes or stack** (a 10 kB script supports ~6 stages with 256-bit commitments). It **is blocked by per-selection opcode cost.** Reaching 128 at practical owner cost needs **s ≲ 2, c ≲ 8**.
- Known mechanisms: s = 9 (layout L, measured), s ≈ 4 (DHS, not qualified).
- Even at s=2, the expected cost (~$6–9 est) exceeds the ≤ $5 target.

## Per-candidate summary
| Candidate | Owner setup | Owner auth | Verify | Adversary (1 witness) | After repeated disclosure |
|---|---|---|---|---|---|
| PQB (C0) | ≤ 2^13 | 2^47.2 tests | ≤ 201 ops | 2^64.05 Grover | 44.94 (UPSTREAM) |
| L-3R/256 | ≤ 2^13 | 2^67.2 | ≤ 201 | 2^82.3 eff | lower, unquantified |
| DHS | ≈ 2^54–55 | ≈ 2^47.5 | est. | ≈ 2^73 nom (HEURISTIC) | subset-amplified |
| Ideal s≤2 (hypothetical) | ≤ 2^13 | ≈ 2^48.2 | 200 ops | ≥ 2^128 eff (modelled attack set) | unquantified |

## CPU micro-benchmark (F-25; 1 core Xeon 2.3 GHz, -O1; relative only, NOT GPU) [EXPERIMENTALLY VERIFIED, CPU]
- **Legacy sighash:** 2.12 µs (532 B), 7.12 (2,356 B), 14.47 (4,636 B), 30.52 (9,956 B) ⇒ ≈ 3.07 ns per script byte, linear.
- **Copy + FindAndDelete:** ≈ 0.64 ns/B.
- **ECDSA recovery:** 33.8 µs. **Candidate test** (point add + affine + serialise + SHA-256 + DER check, no batch inversion): 2.35 µs. **SHA-256 (33 B):** 0.25 µs.
- **⇒ PQB owner CPU-time split:** tests 2^47.2 × 2.35 µs ≈ 3.8·10^8 s; digests 2^40.78 × 48.3 µs ≈ 9.1·10^7 s. **Digest share ≈ 19%**, rising to ≈ 24% for 10 kB scripts.
- Candidate tests and digests must stay separate units. GPU ratios (batch inversion, midstates) are unmeasured.
