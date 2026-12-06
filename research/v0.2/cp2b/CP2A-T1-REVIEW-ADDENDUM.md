# CP2A-T1 Review Addendum v1 (CP2B)

The CP2A artifacts are unchanged; this addendum qualifies them.

1. **Joint conditional independence.** T1 requires (x, r) to be **jointly** independent of H, where r is everything in A's view other than y and H: public data and other oracles. Pred is taken conditional on r. Independence of x alone is not sufficient if r depends on H.
2. **Query conversion.** A k-parallel q-round algorithm is simulated exactly by a sequential algorithm making Q = kq queries, because parallel queries on separate registers are equivalent to sequential ones. The bounds with k = 1 and q = Q therefore hold for every adversary with Q total queries. This replaces CP2A's inequality-based conversion. **Q = 0:** ε_alt = (√(10/M) + 1/√M)² (B's own query) and ε_rec = Pred.
3. **Tightness, qualified.** "Tight up to constants" means that known generic attacks (Grover search over Y, or over the support of D) reach the same orders Θ(Q²/M) and Θ(Q²·2^{-s}) in the regime where these are small and D is flat. It is **not** claimed for non-flat D, for large Q²/M, or for every parameter regime.
4. **Exact vs displayed.** Acceptance decisions (thresholds) are made with exact rational comparisons in the scripts. Displayed log2 values are floating-point approximations rounded up to 10^-6 and are not used for decisions.
5. **Improved recovery term (candidate, pending review).** The direct hybrid (CP2B §4 with T = 1) gives **ε_rec ≤ (1 + 2q√k)²·Pred**, with no marking oracle. Exact evaluation **confirms** the improved sufficient thresholds: **s ≥ 260** for total < ½ and **s ≥ 262** for total ≤ ⅛, versus 262 and 264 with the CP2A constant (t2b_bounds_output.txt).
