# FORS Numerical Qualification v0.2 (F-112)

**v4 defect reproduced (CERTIFIED evidence).** v4 `chernoff_m` evaluated −μ + m(1 + ln μ − ln m) in float64, which cancels catastrophically at large μ. Re-evaluated with outward-rounded Decimal intervals at target −135:

| μ | v4 m | certified log2 tail | meets −135? |
|---|---|---|---|
| 2^20 | 1,062,617 | −135.02395445 | yes |
| 2^30 | 1,074,190,132 | −135.00107209 | yes |
| 2^40 | 1,099,525,972,601 | −134.99986584 | **no** |
| 2^48 | 281,475,205,261,788 | −133.86633925 | **no** |
| 2^60 | 1,152,921,504,606,849,025 | −2.6268 × 10^-12 | **no** |

All values match the supervisor's figures to within 10^-8. In the actual v4 q = 2^64 scenario, **11 uncapped selections (g = 1…11) are certified to fail** their own target, also matching the supervisor. The v4 bound (−250.152) is therefore **withdrawn as numerically unsupported**. v4 code and outputs are preserved.

## v5 method (`bqs_qsec_models_v5.py`)
1. **Mean bound, exact rational.** μ̄_g = 2^64 · min(1, (q·2^-64)^g / g!) ≥ E[#instances with ≥ g signatures], by a union bound over g-subsets. No binomial-tail numerics and no geometric remainder are needed.
2. **Chernoff tail.** For negatively associated indicators (Dubhashi–Ranjan; supervisor-verified source): P(X ≥ m) ≤ e^-μ(eμ/m)^m. This is increasing in μ for m > μ, so evaluating at μ̄ is conservative.
3. **Enclosure.** + − × ÷ use ROUND_FLOOR and ROUND_CEILING contexts. ln and exp are correctly rounded (ROUND_HALF_EVEN, ≤ ½ ulp), and are widened with next_minus and next_plus. A threshold is accepted only if m > μ̄ and the **upper** enclosure is ≤ the **lower** enclosure of ln(allocation).
4. **Failure budget, exact Fraction arithmetic.**
   - ε_G = μ̄_G ≤ 2^-129 for maximum occupancy ≥ G.
   - Each Chernoff event gets 2^-129/(G − 1).
   - Deterministic caps ⌊q/g⌋ consume nothing.
   - The verified total is ≤ 2^-128 for every q.
5. **Final bound.** P(fresh digest covered) ≤ Σ_g m_g(g^22 − (g − 1)^22) / 2^(64+308). log2 is taken with outward rounding.
6. **Cross-check.** At precision 120 the selections are identical and the bound differs by < 10^-30. This is supporting evidence only; the rigour comes from step 3.

## Results (numerics CERTIFIED; model CONDITIONAL on ROM uniform selection and negative association; covering attack only)
| q | G | log2 bound (upper) | log2 mean (v2, heuristic) | idealized Grover log2 iterations | total failure (log2) |
|---|---|---|---|---|---|
| 1 | 2 | −372 (exact) | −372.000 | 184.651 | 0 (deterministic) |
| 2^16 | 4 | −336.13063 | −356.000 | 166.717 | −129.415 |
| 2^24 | 5 | −326.99871 | −348.000 | 162.151 | −129.415 |
| 2^32 | 6 | −319.91756 | −339.999 | 158.610 | −129.317 |
| 2^48 | 11 | −297.91728 | −318.904 | 147.610 | −129.147 |
| 2^56 | 18 | −281.07546 | −298.950 | 139.189 | −128.959 |
| 2^60 | 27 | −267.59004 | −282.649 | 132.447 | −129.051 |
| 2^64 | 47 | **−249.44242** | −256.008 | **123.373** | −128.993 |

## Classification
- **CERTIFIED:** every numerical inequality above.
- **CONDITIONAL:** applicability (ROM idealization of H_msg and PRF_msg; negative association; covering attack only).
- **Not proven:** ITSR for SHA-512 H_msg; transcript and QRAM costs.

The result is not a cryptographic security proof.
