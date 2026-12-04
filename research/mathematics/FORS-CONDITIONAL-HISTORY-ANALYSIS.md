# FORS Conditional-History Analysis (F-90 / F-103)

## Model
- q signatures under one key.
- Each signature selects a FORS instance uniformly among 2^h = 2^64 and k = 22 indices in [0, 2^14). This is an idealization of H_msg as a random oracle, with R pseudorandom under PRF_msg.
- A forgery by covering means a fresh H_msg output whose 22 indices are all revealed in its own instance. This is the generic attack on ITSR.

## Bound (mathematically derived, CONDITIONAL)
- **Fixed-history success.** For a fixed history, P(H) = 2^-64 · Σ_I Π_j r_{I,j}/2^14 ≤ 2^-64 · Σ_I (γ_I/2^14)^22, where γ_I is the number of signatures in instance I.
- **Occupancy rewrite.** Σ_I γ_I^k = Σ_g N_{≥g}·(g^k − (g−1)^k).
- **Bound on each N_{≥g}.** With probability ≥ 1 − 2^-128 over histories, N_{≥g} ≤ min(⌊q/g⌋, m_g):
  - m_g comes from the Chernoff tail e^-μ(eμ/m)^m;
  - the maximum occupancy is below G by a union bound;
  - the binomial tails are summed with an explicit geometric remainder.
- **Assumption A-NA.** The indicators {γ_I ≥ g} are negatively associated (Dubhashi–Ranjan; cited from general knowledge, not retrieved here), so the Chernoff bound applies.
- **What this is.** An **upper bound on the conditional success** of one fresh query for all but 2^-128 of histories. It is a concentration statement, unlike the v2/v3 expected-occupancy heuristic.

| q | G | log2 bound (w.p. ≥ 1−2^-128) | log2 mean (v2) | idealized Grover log2 iterations from bound | transcript bytes log2 | revealed-leaf bytes log2 |
|---|---|---|---|---|---|---|
| 1 | 2 | -372.000 | -372.000 | 184.651 | 14.86 | 9.46 |
| 2^16 | 4 | -336.131 | -356.000 | 166.717 | 30.86 | 25.46 |
| 2^24 | 5 | -326.999 | -348.000 | 162.151 | 38.86 | 33.46 |
| 2^32 | 6 | -319.918 | -339.999 | 158.610 | 46.86 | 41.46 |
| 2^48 | 11 | -297.917 | -318.904 | 147.610 | 62.86 | 57.46 |
| 2^56 | 18 | -281.075 | -298.950 | 139.189 | 70.86 | 65.46 |
| 2^60 | 27 | -267.590 | -282.649 | 132.447 | 74.86 | 69.46 |
| 2^64 | 46 | -250.152 | -256.008 | 123.728 | 78.86 | 73.46 |

## Interpretation
- **At q_policy = 2^16:** conditional success ≤ 2^-336.13, i.e. ≥ 166.72 idealized iterations, far above 128. The policy remains unenforced and unproven as a threshold.
- **At 2^64:** the high-probability bound (2^-250.15, 123.73 iterations) is dominated by rare instances with about 45 signatures. It is weaker than the mean (−256.01). The bound crosses 128 iterations between 2^60 and 2^64.
- **Truncation.** The v2 cap γ ≤ 400 is superseded. The union bound proves the maximum occupancy is below G for all but 2^-129 of histories.
- **Not costed:** obtaining q classical signatures (transcript sizes above), the quantum-accessible membership oracle over q·k revealed leaves (QRAM), and the step from a covering forgery to a complete unauthorized spend (S3 composition).
- **Classification.** The bound is CONDITIONAL on ROM/PRF idealization and A-NA, and applies to the covering attack only. It is **not a security guarantee and not a qualified attack.** ITSR itself remains conjectured (HK22 Table 1).
