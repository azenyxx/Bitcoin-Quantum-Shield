# QSEC Metrics v0.9

v0.8 conventions are unchanged: target ≥ 128 at success ≥ 1/2; nominal exponent, Grover iterations, phase-oracle calls and forward evaluations are reported separately; logical resources NOT ESTABLISHED.

Additions (v3 model):
1. **Every iteration figure carries a status:** EXACT_VERIFIED, UNREACHABLE_PROVEN, NOT_FOUND_WITHIN_BOUNDS or ASYMPTOTIC_UNVERIFIED.
   - Only EXACT_VERIFIED states an achieved probability.
   - A k = 0 result reports a null log2 count, never −∞.
2. **Cryptographic-width figures** (p < 2^-60) are ASYMPTOTIC_UNVERIFIED: the relative error is O(√p) and is not separately verified.
3. **H320 at success 1/2:**

   | T | log2 iterations |
   |---|---|
   | 1 | 158.6515 |
   | 2^10 | 153.6515 |
   | 2^20 | 148.6515 |
   | 2^30 | 143.6515 |
   | 2^40 | 138.6515 |

   These are idealized search figures, identical to v2.
4. **Inputs are validated before arithmetic.** Generated JSON is strict: no NaN or Infinity, and −∞ is mapped to null with an explicit flag.
5. **FORS figures are heuristic estimates** (F-103), not QSEC values.
