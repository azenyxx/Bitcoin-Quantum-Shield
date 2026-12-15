# CP2B-R1 — Corrected multi-target theorem (candidate, pending review)

**Theorem MT-K.** Under (J), for single-level hidden-input targets y_i = H(x_i), i = 1..T, M = |Y|, and Q ≥ 0 total queries (sequential worst case):

**Pr[Win] ≤ T·((Q + T)·√(10/M) + 1/√M)² + (1 + 2Q)²·Π_K**

The events are kept distinct:
- **Alternative preimage** (x′ ∉ U): first term, by CP2B Lemma A_T. It remains valid with duplicate patterns, because the reduction samples X⃗ itself and K is known to it. Accidental equal d_j values only shrink the target set.
- **Original-input recovery** (x′ ∈ U, including **cross-target openings**): second term, by R_K.
- **Duplicate hidden inputs:** absorbed through K.
- **Accidental collisions between distinct inputs:** allowed in both reductions and not subtracted.

**Corrections to CP2B wording.**
- The fixed-set bound is retained as a **union bound** over T single-target applications of CFHL Example 5.18.
- CP2B's statement that this "equals the direct application of Thm 5.17" is **withdrawn as unverified**: the recognizability conditions for sets were not checked.
- **CFHL limitation:** Example 5.18 was read through a web extract and confirmed by the supervisor (p. 17). It is **not hash-pinned**.

## Numerical qualification
Exact rational decisions in r1_checks.py; Q = 2^128, M = 2^320; the smallest integer s meeting each budget.

| T | s under A/B: H∞(x_i given r, K) ≥ s (< ½ / ≤ ⅛) | s for independent inputs with chance duplicates, via Π + Pr[K ≠ discrete] (< ½ / ≤ ⅛) |
|---|---|---|
| 1 | **260 / 262** | 260 / 262 |
| 2^10 | 270 / 272 | 279 / 281 |
| 2^20 | 280 / 282 | 299 / 301 |
| 2^30 | 290 / 292 | 319 / 321 |
| 2^40 | **300 / 302** | 339 / 341 (pessimistic bound) |

The previously reported thresholds (260 / 262 and 300 / 302) **remain valid** when s is defined conditional on (r, K), or on r alone under pairwise-distinct or fixed-pattern inputs.

They are **sufficient, not necessary**, and they are **not properties of actual BQS leaves**. Dependent Merkle roots (T2) are not covered.
