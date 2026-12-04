# PQB model verification (CP2)
Sources: `reference/python/model_verification.py`, the Core harness `mult` mode, upstream `whitepaper.tex` and `rc_model.py`.

## The five figures
| Figure | Probability space and conditioning | BQS value | Status |
|---|---|---|---|
| 45.4259 | uniform 32-byte string parses as strict DER (BIP66 IsValidSignatureEncoding), any hashtype byte; 24 (lenR,lenS) splits with lenR+lenS=25 | 45.4259 | MATHEMATICALLY DERIVED (exact) |
| 46.011 | the same, **and** the signature yields a recoverable key: r,s ∈ [1,n), and lift_x(r) or (r+n<p and lift_x(r+n)) exists. Recovery probability is 3/4 when r < p−n (r ≤ ~16 bytes) and 1/2 otherwise, which averages to ≈ 2/3 (= +log2 1.5) | 46.0116 | HEURISTIC ("x is on the curve w.p. 1/2"). Upstream 46.011 agrees |
| 46.840 | 20-byte string (RIPEMD160/SHA-1 output), verify form: DER-only 46.4254 + log2(4/3) | 46.8423 | HEURISTIC. Upstream 46.8404; the 0.002 gap is BQS excluding r=0 and s=0 |
| 45.840 | 46.840 − log2 2: best case with the minimum multiplicity m=2 ((x,±y) cannot be told apart) | — | Arithmetic on the upstream best case |
| 68.76 | 3·45.840/2: **three stages**, every stage using the 20-byte verify-form predicate at m=2 | — | UPSTREAM CLAIM, scoped to two rounds plus pin. PQB itself uses the 32-byte DER-only form. Not a family limit (see CONDITIONAL-BOUND-ANALYSIS) |
| 0.0459 | discarding the SIGHASH_SINGLE class (hashtype&0x1f == 3, i.e. 1/32) | 0.0458 | MATHEMATICALLY DERIVED |

## Multiplicities 6/12/4
- **Exact curve arithmetic (MATHEMATICALLY DERIVED):** x=1 is on secp256k1, 1+n is not, so r=1 has 2 recovery points. r=2 is the smallest r where both r and r+n lift, giving 4 points. For r ≤ 40: 23 values give 2 points, 8 give 4, 9 give 0.
- **Encodings:** compressed, uncompressed and hybrid (06/07) are all accepted at consensus. STRICTENC (policy) rejects hybrid.
- **Through Core v32.1 VerifyScript (EXPERIMENTALLY VERIFIED, `mult 40`):** every 2-point r gives 6 consensus-accepted keys; every 4-point r gives 12, of which 4 are compressed (so m=4 under OP_SIZE 33). Under STRICTENC the counts are 4 and 8.
- **Result:** m_pin=6 (r=1), m_1=12, m_2=4 are confirmed. Which r values the mainnet script's menus use was read from the script layout, not decoded per entry [UNVERIFIED detail].

## Forger cost
SEC = 3·45.4259 − log2(288) = 128.1076526994. QSEC = SEC/2 = 64.0538263497, or 63.705 with the π/4 constant [MATHEMATICALLY DERIVED, given A2].

**A2 (independence) remains HEURISTIC.** The three digests share tx' but have different scriptCodes (after FindAndDelete). The m keys per digest are related points (±y, P vs P', where P' comes from the r+n lift) whose SHA-256 inputs differ.
No proof exists, and reduced-parameter correlation tests can only *detect* correlation. None were run in CP2 (carried to CP3).

## Owner cost (expected; units separated)
| Stage | m·K | Candidate tests | Digests = EC scalar mults |
|---|---|---|---|
| Pin | 72 | 2^45.43 | 2^39.26 |
| R1 | 192 | 2^45.43 | 2^37.84 |
| R2 | 64 | 2^45.43 | 2^39.43 |
| **Total** | | **2^47.01** | **2^40.58** |

Point additions ≈ candidate tests.
- **Percentiles** (sum of 3 roughly equal exponential stages): p50 0.89×, p95 2.10×, p99 2.80× the mean [MATHEMATICALLY DERIVED].
- **GPU time:** 6.15–8.38 GPU-hours mean at the upstream-claimed rates [UPSTREAM CLAIM, rates not measured].
- **Search-space margin:** C(109,8) = 2^38.47 against the 2^37.84 needed, and C(101,9) = 2^40.93 against 2^39.43. Round exhaustion (forcing a re-pin) has probability about e^-1.54 and e^-2.8. The calibrated owner cost including re-pins is 2^47.45 tests.
