# CP8D-B-R1 model output v3 (generated; do not edit)

## H320 Grover iterations, success 1/2 (ASYMPTOTIC_UNVERIFIED regime, p < 2^-60)

| T | log2 iterations |
|---|---|
| 2^0 | 158.6515 |
| 2^10 | 153.6515 |
| 2^20 | 148.6515 |
| 2^30 | 143.6515 |
| 2^40 | 138.6515 |

## Grover boundary semantics (F-102)

Statuses: EXACT_VERIFIED (smallest k, achieved probability re-evaluated in float64), UNREACHABLE_PROVEN (theta/pi rational, periodic), NOT_FOUND_WITHIN_BOUNDS (bounded search, inconclusive), ASYMPTOTIC_UNVERIFIED (p < 2^-60).

- p=1, s=1/2: k=0. p=1/2, s=0.99: UNREACHABLE_PROVEN. p=1/4, s=0.9: k=1. p=0.3, s=0.99: EXACT_VERIFIED k=9.

## FORS (F-103)

IDEALIZED HEURISTIC ESTIMATE - NOT A QUALIFIED ATTACK, NOT A SECURITY GUARANTEE.

EXPECTED-OCCUPANCY HEURISTIC: sums gamma-classes whose EXPECTED instance count is >= 1. This is an expectation statement, NOT a concentration bound on the success probability conditioned on a fixed signing history (formal bound: CP8D-A-R1).

Assumptions:
- gamma (signatures landing in one FORS instance) truncated at 400; omitted terms are not bounded in this model
- instance and FORS-index selection modelled as independent uniform (random-oracle idealization)
- transcript acquisition (q honest signatures under one key) and quantum-accessible membership over ~q*k revealed leaves are NOT costed

## Checks

- PASS F-100 NaN log2_adv rejected (was COMPLETE in v2)
- PASS F-101 NaN term budget rejected (was COMPLETE in v2)
- PASS F-101 NaN global budget rejected
- PASS +inf log2_adv rejected
- PASS +inf / -inf budgets rejected
- PASS non-numeric and boolean values rejected
- PASS -inf accepted as exact zero probability (other terms still summed)
- PASS all-zero composition: COMPLETE, zero_probability, total null
- PASS duplicate term name rejected
- PASS empty term name rejected
- PASS unknown term carrying a value rejected (ambiguous)
- PASS v2 behaviour kept: 2^-10 + 2^-10 = 2^-9
- PASS v2 behaviour kept: missing SIGNATURE / OTHER -> INCOMPLETE
- PASS v2 behaviour kept: unit / metric / budget / >0 errors
- PASS S1 INCOMPLETE, no numeric guarantee
- PASS F-102 p=1, success 1/2 -> k=0 (EXACT_VERIFIED)
- PASS F-102 p=1/2, success 0.99 -> UNREACHABLE_PROVEN (sup 1/2)
- PASS F-102 p=1/2, success 1/2 -> k=0
- PASS F-102 p=1/4, success 0.9 -> k=1, achieved 1
- PASS F-102 bounded search inconclusive -> NOT_FOUND_WITHIN_BOUNDS
- PASS F-102 p=0.3, success 0.99 resolved by bounded search with verified probability
- PASS F-102 sweep p=2^-1..2^-30 x success {0.1,0.5,0.9,0.99}: every result EXACT_VERIFIED (achieved >= s, k minimal) or UNREACHABLE_PROVEN with sup < s (p=1/2 only)
- PASS F-102 invalid p rejected (0, -0.1, 1.5, NaN, inf, bool)
- PASS F-102 invalid success rejected (0, 1.5, NaN, -inf)
- PASS F-102 negative / NaN log2_inv_p rejected
- PASS F-102 p=2^-40 exact and verified, close to asymptotic
- PASS F-102 p<2^-60 labelled ASYMPTOTIC_UNVERIFIED
- PASS H320 success-1/2 = 158.6515/153.6515/148.6515/143.6515/138.6515
- PASS H320 values bit-identical to v2
- PASS multi-user valid inputs reproduce v2 table
- PASS invalid U rejected (0, -1, 1.5, True, 2.0)
- PASS invalid alpha rejected (0, -1, NaN, inf)
- PASS invalid c rejected (0, -1, NaN, inf)
- PASS invalid success / n rejected
- PASS F-103 FORS reclassified: heuristic, not concentration, not a qualified attack
- PASS F-103 FORS numbers unchanged from v2 (2^64 mean -256.008)
- PASS strict JSON: NaN/+inf refused by serializer guard
- PASS historical v2 rerun: 19/19 and byte-identical JSON and markdown (v1 also re-verified inside v2)
