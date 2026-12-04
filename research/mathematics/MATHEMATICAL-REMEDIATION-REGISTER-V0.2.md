# Mathematical Remediation Register v0.2 (CP8D-B-R1)

v0.1 (MATHEMATICAL-REMEDIATION-REGISTER.md) and all v1/v2 models and outputs are unchanged. Corrections are in `bqs_qsec_models_v3.py` and MODEL-OUTPUT-V3.md.

## Carried forward
F-89 to F-98: status as in v0.1, with these amendments:
- F-90 is superseded in classification by F-103.
- F-96 is refined by F-104.

## New
| ID | Finding | Correction | Status |
|---|---|---|---|
| F-99 | Active suite lacked historical CP7 coverage | See research/shield/ACTIVE-REGRESSION-COVERAGE-V0.3.1.md | RESOLVED (experimentally verified) |
| F-100 | `compose()` accepted NaN log2_adv as COMPLETE | All numerics validated before arithmetic. NaN and +∞ are rejected; −∞ is accepted only as log2_adv (exact zero probability, reported as `zero_probability: true`, total `null`). Booleans, non-numbers, duplicate or empty names, and unknown terms carrying values are rejected | RESOLVED (tested; v2 reproduction of the defect recorded) |
| F-101 | NaN budget accepted as COMPLETE | Global and per-term budgets must be finite | RESOLVED |
| F-102 | Rounded analytic Grover count assumed to reach the target | Domain p, s ∈ (0, 1]. Statuses: `EXACT_VERIFIED` (k = 0 when p ≥ s; otherwise k < k0 excluded analytically, k0… evaluated, achieved probability re-evaluated in float64), `UNREACHABLE_PROVEN` (θ/π rational with known period: p ∈ {1, 3/4, 1/2, 1/4}), `NOT_FOUND_WITHIN_BOUNDS` (search capped at 2^20 iterations beyond k0; no unreachability claim), `ASYMPTOTIC_UNVERIFIED` (p < 2^-60). Verified examples: p = 1, s = 1/2 → k = 0; p = 1/2, s = 0.99 → UNREACHABLE_PROVEN. H320 values preserved bit-identically | CORRECTED (mathematically derived; float64 verification) |
| F-103 | Typical-history FORS figure presented as conditional success | Reclassified: expected-occupancy **heuristic**, not a concentration bound. Truncation γ ≤ 400 is unbounded in the model; uniform-selection idealization; transcript and membership-oracle costs not counted. Not a qualified attack, not a guarantee. Formal bound assigned to CP8D-A-R1 | CORRECTED (heuristic) |
| F-104 | Genesis hash alone does not separate forks sharing genesis | **Future BQSAM v3 requirement (conceptual):** explicitly define chain identity, experimental consensus-domain identity, protocol version, activation-domain separation and intended cross-fork replay behaviour. BQSAM v2 unchanged; v3 not implemented | REGISTERED |

## Owner policy decisions (recorded, CP8D-B-R1 §8)
- Primary profile: **BQS-320-HIGH**.
- BQS-256-REFERENCE: historical research only.
- QSEC target ≥ 128 at principal adversarial success probability ≥ 1/2.
- Provisional operational signing policy: ≤ 2^16 signatures per key. **Not consensus-enforced; not a proven security bound.**
- Adversarial multi-party tree construction stays outside the supported v0.1 model.
- BQSAM v3 chain-domain separation remains future work.

Overall verdict: **QSEC128-NOT-ESTABLISHED.**
